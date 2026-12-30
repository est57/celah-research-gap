//! What the researcher entered by hand: the categories of one document on one axis. A
//! document marked without any category means "not stated", which also overrides the draft.

use super::{ai, invalid};
use crate::error::AppResult;
use rusqlite::{params, Connection};
use std::collections::HashMap;

/// Hand-made entries of an axis: document id to its category ids.
pub fn entries(conn: &Connection, axis: i64) -> AppResult<HashMap<i64, Vec<i64>>> {
    let mut stmt = conn.prepare(
        "SELECT s.paper_id, v.id FROM paper_facet_set s
         LEFT JOIN paper_facets f ON f.paper_id = s.paper_id AND f.value_id IN (SELECT id FROM facet_values WHERE axis_id = s.axis_id)
         LEFT JOIN facet_values v ON v.id = f.value_id
         WHERE s.axis_id = ?1 ORDER BY s.paper_id, v.position",
    )?;
    let mut out: HashMap<i64, Vec<i64>> = HashMap::new();
    for row in stmt.query_map(params![axis], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<i64>>(1)?)))? {
        let (paper, value) = row?;
        out.entry(paper).or_default().extend(value);
    }
    Ok(out)
}

/// Replaces the document's categories on this axis.
pub fn set_entry(conn: &mut Connection, paper: i64, axis: i64, values: &[i64]) -> AppResult<()> {
    let known: Vec<i64> = conn.prepare("SELECT id FROM facet_values WHERE axis_id = ?1")?.query_map(params![axis], |r| r.get(0))?.collect::<Result<_, _>>()?;
    let paper_exists = conn.prepare("SELECT 1 FROM papers WHERE id = ?1")?.exists(params![paper])?;
    if !paper_exists || known.is_empty() || values.len() > known.len() || values.iter().any(|v| !known.contains(v)) {
        return invalid(crate::tr!("dokumen atau kategori tidak ditemukan; muat ulang halaman ini", "document or category not found; reload this page"));
    }
    let tx = conn.transaction()?;
    remove(&tx, paper, axis)?;
    tx.execute("INSERT INTO paper_facet_set (paper_id, axis_id) VALUES (?1, ?2)", params![paper, axis])?;
    for v in values {
        tx.execute("INSERT OR IGNORE INTO paper_facets (paper_id, value_id) VALUES (?1, ?2)", params![paper, v])?;
    }
    tx.commit()?;
    Ok(())
}

/// Back to what the text says.
pub fn clear_entry(conn: &mut Connection, paper: i64, axis: i64) -> AppResult<()> {
    let tx = conn.transaction()?;
    remove(&tx, paper, axis)?;
    tx.commit()?;
    Ok(())
}

fn remove(conn: &Connection, paper: i64, axis: i64) -> AppResult<()> {
    conn.execute("DELETE FROM paper_facets WHERE paper_id = ?1 AND value_id IN (SELECT id FROM facet_values WHERE axis_id = ?2)", params![paper, axis])?;
    conn.execute("DELETE FROM paper_facet_set WHERE paper_id = ?1 AND axis_id = ?2", params![paper, axis])?;
    Ok(())
}

/// Deletes a category. A document whose only entry it was returns to the draft: losing the
/// category must not read as "not stated".
pub(super) fn forget_value(conn: &Connection, axis: i64, value: i64) -> AppResult<()> {
    conn.execute(
        "DELETE FROM paper_facet_set WHERE axis_id = ?1 AND paper_id IN (SELECT paper_id FROM paper_facets WHERE value_id = ?2)
         AND NOT EXISTS (SELECT 1 FROM paper_facets f JOIN facet_values v ON v.id = f.value_id
                         WHERE f.paper_id = paper_facet_set.paper_id AND v.axis_id = ?1 AND v.id <> ?2)",
        params![axis, value],
    )?;
    conn.execute("DELETE FROM paper_facets WHERE value_id = ?1", params![value])?;
    ai::forget_value(conn, axis, value)?;
    conn.execute("DELETE FROM facet_values WHERE id = ?1", params![value])?;
    Ok(())
}

/// Hands the entries of a merged duplicate to the record kept, on axes it has none for.
pub fn move_to(conn: &Connection, keep: i64, drop: i64) -> AppResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO paper_facets (paper_id, value_id)
         SELECT ?1, f.value_id FROM paper_facets f JOIN facet_values v ON v.id = f.value_id
         WHERE f.paper_id = ?2 AND v.axis_id NOT IN (SELECT axis_id FROM paper_facet_set WHERE paper_id = ?1)",
        params![keep, drop],
    )?;
    conn.execute("INSERT OR IGNORE INTO paper_facet_set (paper_id, axis_id) SELECT ?1, axis_id FROM paper_facet_set WHERE paper_id = ?2", params![keep, drop])?;
    conn.execute("DELETE FROM paper_facets WHERE paper_id = ?1", params![drop])?;
    conn.execute("DELETE FROM paper_facet_set WHERE paper_id = ?1", params![drop])?;
    ai::move_to(conn, keep, drop)
}
