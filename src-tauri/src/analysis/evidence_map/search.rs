//! Recent literature on one cell: a query from the terms of both categories and the
//! collection's topic, and the same reading of what comes back as the map itself uses.

use super::classify::Reader;
use super::text::normalize;
use crate::analysis::{cooccur, idea};
use crate::db::facets::{self, Axis};
use crate::error::AppResult;
use rusqlite::Connection;
use std::collections::HashMap;

/// Terms per category in the query; the longest URL stays well under the server's limit.
const IN_QUERY: usize = 12;

pub struct CellSearch {
    /// Ways of writing the topic; empty searches every field.
    pub topic: Vec<String>,
    row: Axis,
    col: Axis,
    readers: [Reader; 2],
}

/// The collection's most frequent keyword, offered as the topic of a check.
pub fn suggested_topic(conn: &Connection) -> AppResult<String> {
    let net = cooccur::build(conn, cooccur::best_field(conn)?, 1)?;
    Ok(net.labels.first().cloned().unwrap_or_default())
}

/// "tuberculosis, TB" as the search uses it; blank text means no topic.
pub fn topic(raw: &str) -> AppResult<Vec<String>> {
    if raw.trim().is_empty() { Ok(Vec::new()) } else { idea::parse(raw) }
}

/// The axis with this category, and only this one.
fn alone(axes: &[Axis], id: i64) -> Option<Axis> {
    axes.iter().find_map(|a| {
        let v = a.values.iter().find(|v| v.id == Some(id))?;
        Some(Axis { values: vec![v.clone()], ..a.clone() })
    })
}

impl CellSearch {
    pub fn new(conn: &Connection, row: i64, col: i64, raw_topic: &str) -> AppResult<Self> {
        let axes = facets::axes(conn)?;
        match (alone(&axes, row), alone(&axes, col)) {
            (Some(r), Some(c)) if r.id != c.id => Ok(Self {
                topic: topic(raw_topic)?,
                readers: [Reader::new(&r, HashMap::new()), Reader::new(&c, HashMap::new())],
                row: r,
                col: c,
            }),
            _ => facets::invalid(crate::tr!("sel tidak ditemukan; muat ulang halaman ini", "cell not found; reload this page")),
        }
    }

    /// `(tuberculosis OR tb OR tbs) AND (survey* OR questionnaire) AND ("health worker*")`: words as
    /// the map reads them, so a term matches its longer forms only where it ends in *.
    pub fn query(&self) -> String {
        let groups = [plurals(&self.topic), words(&self.row), words(&self.col)];
        groups.iter().filter_map(|g| any_of(g)).collect::<Vec<_>>().join(" AND ")
    }

    /// The same in a few plain words, for searches without operators.
    pub fn plain(&self) -> String {
        let first = |a: &Axis| words(a).first().map(|w| w.trim_end_matches('*').to_string());
        self.topic.first().cloned().into_iter().chain(first(&self.row)).chain(first(&self.col)).collect::<Vec<_>>().join(" ")
    }

    /// The text falls in both categories and mentions the topic.
    pub fn matches(&self, title: &str, abstract_text: Option<&str>, countries: &[String]) -> bool {
        let raw = format!("{title}. {}", abstract_text.unwrap_or(""));
        let normalized = normalize(&raw);
        let authors = countries.to_vec();
        // No stored entry has id 0, so only the text and the authors' countries are read.
        let on = |r: &Reader| !r.place(0, &raw, &normalized, Some(&authors)).values.is_empty();
        self.readers.iter().all(on) && (self.topic.is_empty() || idea::any_form(&idea::stems(&raw), &self.topic))
    }
}

/// What names the category in a text: its terms, or the country's names.
pub(super) fn words(axis: &Axis) -> Vec<String> {
    let Some(v) = axis.values.first() else { return Vec::new() };
    match &v.code {
        Some(code) => super::place::names_of(code),
        None => v.terms.clone(),
    }
}

/// The topic also matches with or without a closing "s", as `idea::any_form` reads it.
fn plurals(forms: &[String]) -> Vec<String> {
    forms.iter().flat_map(|f| [f.clone(), f.strip_suffix('s').map_or_else(|| format!("{f}s"), Into::into)]).collect()
}

fn any_of(terms: &[String]) -> Option<String> {
    let mut out: Vec<String> = Vec::new();
    for t in terms {
        // Only letters, digits and spaces reach the query, so no term can add an operator.
        let text = normalize(t).trim().to_string();
        if text.is_empty() {
            continue;
        }
        let text = if t.trim_end().ends_with('*') { format!("{text}*") } else { text };
        let quoted = if text.contains(' ') { format!("\"{text}\"") } else { text };
        if !out.contains(&quoted) {
            out.push(quoted);
        }
    }
    out.truncate(IN_QUERY);
    (!out.is_empty()).then(|| format!("({})", out.join(" OR ")))
}
