//! Stored retraction lookups: which documents still need one, and the ones with a warning.

use crate::crossref::retractions::Notice;
use crate::error::AppResult;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::collections::HashMap;

/// Documents whose DOI can be looked up (the same rule as `filter_safe_doi`).
const CHECKABLE: &str = "p.doi LIKE '10.%' AND length(p.doi) <= 300 AND instr(p.doi, ',') = 0 AND instr(p.doi, '|') = 0 AND instr(p.doi, ' ') = 0";
/// Retractions appear years after publication, so a lookup counts for 30 days.
const DUE: &str = "NOT EXISTS (SELECT 1 FROM paper_retractions r WHERE r.paper_id = p.id AND r.due = 0 AND r.checked_at > datetime('now', '-30 days'))";
/// Rows sent to the window at most.
const MAX_LIST: i64 = 200;

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Flagged {
    pub id: i64,
    pub title: String,
    pub authors: String,
    pub year: Option<i32>,
    /// "retracted" or "concern".
    pub status: String,
    pub noticed_on: Option<String>,
    pub has_notice: bool,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RetractionStatus {
    pub total: i64,
    /// Documents looked up and known to Crossref.
    pub checked: i64,
    /// Documents never looked up or due again.
    pub pending: i64,
    pub retracted: i64,
    pub concern: i64,
    pub last_checked: Option<String>,
    pub flagged: Vec<Flagged>,
}

pub fn remaining(conn: &Connection) -> AppResult<i64> {
    Ok(conn.query_row(&format!("SELECT COUNT(*) FROM papers p WHERE {CHECKABLE} AND {DUE}"), [], |r| r.get(0))?)
}

/// (id, DOI) of up to `limit` documents due for a lookup.
pub fn pending(conn: &Connection, limit: i64) -> AppResult<Vec<(i64, String)>> {
    let mut stmt = conn.prepare(&format!("SELECT p.id, p.doi FROM papers p WHERE {CHECKABLE} AND {DUE} ORDER BY p.id LIMIT ?1"))?;
    let rows = stmt.query_map(params![limit], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Makes every document due again; the known warnings stay until the new answer arrives.
pub fn expire(conn: &Connection) -> AppResult<()> {
    conn.execute("UPDATE paper_retractions SET due = 1", [])?;
    Ok(())
}

/// Stores the answer for each asked document; one missing from `found` is unknown to Crossref.
pub fn save(conn: &mut Connection, asked: &[(i64, String)], found: &HashMap<String, Option<Notice>>) -> AppResult<()> {
    let tx = conn.transaction()?;
    {
        // The document may have been deleted while the request ran.
        let mut put = tx.prepare_cached(
            "INSERT INTO paper_retractions (paper_id, known, status, notice_doi, noticed_on) SELECT id, ?2, ?3, ?4, ?5 FROM papers WHERE id = ?1
             ON CONFLICT(paper_id) DO UPDATE SET known = excluded.known, status = excluded.status, notice_doi = excluded.notice_doi,
                noticed_on = excluded.noticed_on, due = 0, checked_at = datetime('now')",
        )?;
        for (id, doi) in asked {
            let hit = found.get(doi);
            let n = hit.and_then(|n| n.as_ref());
            put.execute(params![id, hit.is_some(), n.map(|n| n.status), n.and_then(|n| n.doi.as_deref()), n.and_then(|n| n.date.as_deref())])?;
        }
    }
    tx.commit()?;
    Ok(())
}

pub fn status(conn: &Connection) -> AppResult<RetractionStatus> {
    let mut stmt = conn.prepare(
        "SELECT p.id, p.title, p.authors, p.year, r.status, r.noticed_on, r.notice_doi IS NOT NULL
         FROM paper_retractions r JOIN papers p ON p.id = r.paper_id WHERE r.status IS NOT NULL
         ORDER BY r.status DESC, p.cited_by DESC, p.id LIMIT ?1",
    )?;
    let flagged = stmt
        .query_map(params![MAX_LIST], |r| Ok(Flagged { id: r.get(0)?, title: r.get(1)?, authors: r.get(2)?, year: r.get(3)?, status: r.get(4)?, noticed_on: r.get(5)?, has_notice: r.get(6)? }))?
        .collect::<Result<_, _>>()?;
    let pending = remaining(conn)?;
    Ok(conn.query_row(
        "SELECT (SELECT COUNT(*) FROM papers), COALESCE(SUM(known), 0), COALESCE(SUM(status = 'retracted'), 0),
                COALESCE(SUM(status = 'concern'), 0), date(MAX(checked_at)) FROM paper_retractions",
        [],
        |r| Ok(RetractionStatus { total: r.get(0)?, checked: r.get(1)?, retracted: r.get(2)?, concern: r.get(3)?, last_checked: r.get(4)?, pending, flagged }),
    )?)
}

/// DOI of the notice about a document.
pub fn notice(conn: &Connection, id: i64) -> AppResult<Option<String>> {
    Ok(conn.query_row("SELECT notice_doi FROM paper_retractions WHERE paper_id = ?1", params![id], |r| r.get(0)).optional()?.flatten())
}

/// Titles of the retracted documents among `ids`, in the given order.
pub fn retracted_titles(conn: &Connection, ids: &[i64]) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare_cached("SELECT p.title FROM papers p JOIN paper_retractions r ON r.paper_id = p.id WHERE p.id = ?1 AND r.status = 'retracted'")?;
    let mut out = Vec::new();
    for id in ids {
        out.extend(stmt.query_row(params![id], |r| r.get::<_, String>(0)).optional()?);
    }
    Ok(out)
}

#[cfg(test)]
#[path = "retractions_tests.rs"]
mod tests;
