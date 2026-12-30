//! Starting sets of axes. "Umum" fits any field; the others are more specific. Each is only
//! a start: the researcher renames, adds and removes categories, or builds an axis alone.

mod engineering;
mod general;
mod health;
mod social;

use super::classify::classify;
use crate::db::facets::{self, Axis, Value};
use crate::error::AppResult;
use crate::tr;
use rusqlite::Connection;
use serde::Serialize;
use std::collections::HashMap;

/// (Indonesian name, English name, terms separated by "|").
type Row = (&'static str, &'static str, &'static str);

pub struct AxisDef {
    id: &'static str,
    en: &'static str,
    /// Empty for the country axis, which takes the collection's own countries.
    rows: &'static [Row],
}

const PLACE: AxisDef = AxisDef { id: "Lokasi", en: "Location", rows: &[] };
/// Countries offered on a new country axis.
const COUNTRIES: usize = 10;

type Template = (&'static str, [&'static str; 2], [&'static str; 2], &'static [AxisDef]);

const TEMPLATES: [Template; 4] = [
    ("general", ["Umum", "General"], ["Semua bidang", "Any field"], &general::AXES),
    ("social", ["Sosial dan pendidikan", "Social science and education"], ["Pendidikan, manajemen, psikologi, ilmu sosial", "Education, management, psychology, social science"], &social::AXES),
    ("health", ["Kesehatan", "Health"], ["Kedokteran, keperawatan, kesehatan masyarakat", "Medicine, nursing, public health"], &health::AXES),
    ("engineering", ["Teknik dan komputer", "Engineering and computing"], ["Rekayasa, informatika, data", "Engineering, informatics, data"], &engineering::AXES),
];

#[derive(Serialize)]
pub struct Info {
    pub id: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub axes: Vec<&'static str>,
}

pub fn list() -> Vec<Info> {
    TEMPLATES.iter().map(|(id, name, note, axes)| Info {
        id, name: tr!(name[0], name[1]), note: tr!(note[0], note[1]), axes: axes.iter().map(|a| tr!(a.id, a.en)).collect(),
    }).collect()
}

/// The most frequent countries of the collection, always with Indonesia when the
/// interface is Indonesian, so its absence can show.
pub fn countries(analysis: &Connection) -> AppResult<Vec<Value>> {
    let probe = Axis { id: 0, name: String::new(), kind: "country".into(), values: all_countries(), entries: 0, ai: 0 };
    let mut count: HashMap<i64, usize> = HashMap::new();
    for p in classify(analysis, &[&probe])? {
        for (id, _) in &p.axes[0].values {
            *count.entry(*id).or_default() += 1;
        }
    }
    let mut ranked: Vec<(usize, &Value)> = probe.values.iter().map(|v| (count.get(&v.id.unwrap_or(0)).copied().unwrap_or(0), v)).collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
    let home = |v: &Value| !crate::lang::english() && v.code.as_deref() == Some("ID");
    let mut out: Vec<Value> = ranked.iter().filter(|(n, v)| *n > 0 || home(v)).take(COUNTRIES).map(|(_, v)| (*v).clone()).collect();
    if let Some((_, id)) = ranked.iter().find(|(_, v)| home(v)).filter(|(_, v)| !out.contains(v)) {
        out.push((*id).clone());
    }
    out.iter_mut().for_each(|v| v.id = None);
    Ok(out)
}

/// Every country once, numbered; the first name listed for a code is its common one.
fn all_countries() -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for (name, code) in crate::geo::names::NAMES {
        if !out.iter().any(|v| v.code.as_deref() == Some(code)) {
            let name = name.split(' ').map(|w| w[..1].to_uppercase() + &w[1..]).collect::<Vec<_>>().join(" ");
            out.push(Value { id: Some(out.len() as i64 + 1), name, code: Some((*code).into()), terms: Vec::new() });
        }
    }
    out
}

/// Adds the template's axes the project does not have yet (by name), its country axis with
/// `countries`. Returns how many.
pub fn apply(conn: &mut Connection, countries: &[Value], id: &str) -> AppResult<usize> {
    let Some((.., axes)) = TEMPLATES.iter().find(|t| t.0 == id) else {
        return facets::invalid(tr!("templat tidak dikenal", "unknown template"));
    };
    let have: Vec<String> = facets::axes(conn)?.into_iter().map(|a| a.name.to_lowercase()).collect();
    let mut added = 0;
    for a in axes.iter().filter(|a| ![a.id, a.en].iter().any(|n| have.contains(&n.to_lowercase()))) {
        let (kind, values) = if a.rows.is_empty() { ("country", countries.to_vec()) } else {
            ("terms", a.rows.iter().map(|(name, en, terms)| Value { name: tr!(*name, *en).into(), terms: terms.split('|').map(Into::into).collect(), ..Default::default() }).collect())
        };
        // A collection that names fewer than two countries gets no country axis.
        if values.len() >= 2 {
            facets::save_axis(conn, None, tr!(a.id, a.en), kind, &values)?;
            added += 1;
        }
    }
    Ok(added)
}
