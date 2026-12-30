//! Axes and categories of the evidence map, as the researcher set them up.

mod ai;
mod cells;
mod check;
mod entries;
#[cfg(test)]
mod tests;
pub use ai::{ai_answers, clear_ai, save_ai, AiAnswer, Outcome};
pub use cells::{cells, clear_cell, mark_irrelevant, save_gap, set_topic, Mark};
pub use entries::{clear_entry, entries, move_to, set_entry};

use check::{checked, clean};
use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

pub const MAX_AXES: usize = 8;
pub const MAX_VALUES: usize = 12;
const MAX_TERMS: usize = 20;
const MAX_NAME: usize = 60;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Axis {
    pub id: i64,
    pub name: String,
    /// "terms": categories are found by their terms. "country": by the country named.
    pub kind: String,
    pub values: Vec<Value>,
    /// Documents the researcher filled in by hand.
    pub entries: i64,
    /// Documents AI was asked about.
    pub ai: i64,
}

/// A category. `id` is None for one about to be created.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Value {
    pub id: Option<i64>,
    pub name: String,
    /// ISO alpha-2 country code, on a country axis.
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub terms: Vec<String>,
}

pub fn invalid<T>(text: impl Into<String>) -> AppResult<T> {
    Err(AppError::Invalid(text.into()))
}

pub fn axes(conn: &Connection) -> AppResult<Vec<Axis>> {
    let mut list = conn
        .prepare("SELECT a.id, a.name, a.kind, (SELECT COUNT(*) FROM paper_facet_set s WHERE s.axis_id = a.id),
                  (SELECT COUNT(*) FROM facet_ai x WHERE x.axis_id = a.id) FROM facet_axes a ORDER BY a.position, a.id")?
        .query_map([], |r| Ok(Axis { id: r.get(0)?, name: r.get(1)?, kind: r.get(2)?, values: Vec::new(), entries: r.get(3)?, ai: r.get(4)? }))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut stmt = conn.prepare("SELECT id, name, code, terms FROM facet_values WHERE axis_id = ?1 ORDER BY position, id")?;
    for axis in &mut list {
        axis.values = stmt
            .query_map(params![axis.id], |r| {
                let terms: String = r.get(3)?;
                Ok(Value { id: r.get(0)?, name: r.get(1)?, code: r.get(2)?, terms: terms.split('\n').filter(|t| !t.is_empty()).map(Into::into).collect() })
            })?
            .collect::<Result<_, _>>()?;
    }
    Ok(list)
}

/// Creates an axis (`id` None) or replaces the name and categories of one. Categories keep
/// their id, so entries made by hand survive a rename; removing a category removes its own.
pub fn save_axis(conn: &mut Connection, id: Option<i64>, name: &str, kind: &str, values: &[Value]) -> AppResult<i64> {
    let existing = axes(conn)?;
    let old = id.map(|id| existing.iter().find(|a| a.id == id).ok_or_else(|| AppError::Invalid(crate::tr!("aspek tidak ditemukan", "aspect not found").into()))).transpose()?;
    let kind = old.map_or(kind, |a| a.kind.as_str());
    let name = clean(name)?;
    if !["terms", "country"].contains(&kind) || (old.is_none() && existing.len() >= MAX_AXES) {
        return invalid(crate::tr!(format!("paling banyak {MAX_AXES} aspek"), format!("at most {MAX_AXES} aspects")));
    }
    if existing.iter().any(|a| Some(a.id) != id && a.name.to_lowercase() == name.to_lowercase()) {
        return invalid(crate::tr!(format!("aspek \"{name}\" sudah ada"), format!("the aspect \"{name}\" already exists")));
    }
    let values = checked(kind, values)?;
    let known: Vec<i64> = old.map(|a| a.values.iter().filter_map(|v| v.id).collect()).unwrap_or_default();
    let kept: Vec<i64> = values.iter().filter_map(|v| v.id).collect();
    if kept.iter().any(|k| !known.contains(k)) || (1..kept.len()).any(|i| kept[..i].contains(&kept[i])) {
        return invalid(crate::tr!("kategori tidak dikenal; muat ulang halaman ini", "unknown category; reload this page"));
    }
    let tx = conn.transaction()?;
    let axis = match id {
        Some(id) => {
            tx.execute("UPDATE facet_axes SET name = ?2 WHERE id = ?1", params![id, name])?;
            id
        }
        None => {
            tx.execute("INSERT INTO facet_axes (position, name, kind) SELECT COALESCE(MAX(position), 0) + 1, ?1, ?2 FROM facet_axes", params![name, kind])?;
            tx.last_insert_rowid()
        }
    };
    for gone in known.iter().filter(|k| !kept.contains(k)) {
        entries::forget_value(&tx, axis, *gone)?;
    }
    let same = |v: &Value| old.is_some_and(|a| a.values.iter().any(|o| o == v));
    if id.is_some() && !values.iter().all(same) {
        ai::forget_open(&tx, axis)?;
    }
    for (i, v) in values.iter().enumerate() {
        let terms = v.terms.join("\n");
        match v.id {
            Some(vid) => tx.execute("UPDATE facet_values SET position = ?2, name = ?3, code = ?4, terms = ?5 WHERE id = ?1", params![vid, i as i64, v.name, v.code, terms])?,
            None => tx.execute("INSERT INTO facet_values (axis_id, position, name, code, terms) VALUES (?1, ?2, ?3, ?4, ?5)", params![axis, i as i64, v.name, v.code, terms])?,
        };
    }
    tx.commit()?;
    Ok(axis)
}

pub fn delete_axis(conn: &Connection, id: i64) -> AppResult<()> {
    if conn.execute("DELETE FROM facet_axes WHERE id = ?1", params![id])? == 0 {
        return invalid(crate::tr!("aspek tidak ditemukan", "aspect not found"));
    }
    Ok(())
}
