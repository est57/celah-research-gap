//! Progress of the screening by two researchers, their agreement and open differences.

use crate::analysis::kappa::{cohen, Agreement};
use crate::error::AppResult;
use rusqlite::Connection;
use serde::Serialize;

/// Differences listed at once; settling one brings up the next.
const LISTED: i64 = 20;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Conflict {
    pub paper_id: i64,
    pub title: String,
    pub year: Option<i32>,
    pub abstract_text: Option<String>,
    pub first: String,
    pub first_reason: String,
    pub first_note: String,
    pub second: String,
    pub second_reason: String,
    pub second_note: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DualState {
    /// "first", "second", or "" when the project takes no part in one.
    pub role: String,
    pub share: i64,
    pub total: i64,
    /// Documents of the set screened in this project.
    pub done: i64,
    /// Decisions received from the second researcher.
    pub received: i64,
    pub agreement: Option<Agreement>,
    pub differing: i64,
    pub settled: i64,
    pub conflicts: Vec<Conflict>,
}

/// Agreement of the decisions made apart, with rows for the first researcher.
/// Reads `main`, so it also works on the filtered analysis connection.
pub fn agreement(conn: &Connection) -> AppResult<Option<Agreement>> {
    let mut stmt = conn.prepare("SELECT first = 'include', second = 'include' FROM main.dual_docs WHERE first IS NOT NULL AND second IS NOT NULL")?;
    let pairs: Vec<(bool, bool)> = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
    Ok(cohen(&pairs))
}

/// (documents decided differently, of those settled).
pub fn differences(conn: &Connection) -> AppResult<(i64, i64)> {
    Ok(conn.query_row("SELECT COUNT(*), COUNT(resolved_at) FROM main.dual_docs WHERE first <> second", [], |r| Ok((r.get(0)?, r.get(1)?)))?)
}

pub fn state(conn: &Connection) -> AppResult<DualState> {
    let set = super::set(conn)?;
    let (total, done, received) = conn.query_row(
        "SELECT COUNT(*), COUNT(s.decision), COUNT(d.second) FROM dual_docs d LEFT JOIN screening s ON s.paper_id = d.paper_id",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    let mut stmt = conn.prepare(
        "SELECT p.id, p.title, p.year, substr(p.abstract, 1, 3000), d.first,
                CASE WHEN s.decision = d.first THEN s.reason ELSE '' END, CASE WHEN s.decision = d.first THEN s.note ELSE '' END,
                d.second, d.second_reason, d.second_note
         FROM dual_docs d JOIN papers p ON p.id = d.paper_id LEFT JOIN screening s ON s.paper_id = p.id
         WHERE d.first <> d.second AND d.resolved_at IS NULL ORDER BY p.year DESC, p.id DESC LIMIT ?1",
    )?;
    let conflicts = stmt
        .query_map([LISTED], |r| {
            Ok(Conflict {
                paper_id: r.get(0)?, title: r.get(1)?, year: r.get(2)?, abstract_text: r.get(3)?,
                first: r.get(4)?, first_reason: r.get::<_, Option<String>>(5)?.unwrap_or_default(), first_note: r.get::<_, Option<String>>(6)?.unwrap_or_default(),
                second: r.get(7)?, second_reason: r.get(8)?, second_note: r.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let (differing, settled) = differences(conn)?;
    let (role, share) = set.map(|s| (s.role, s.share)).unwrap_or_default();
    Ok(DualState { role, share, total, done, received, agreement: agreement(conn)?, differing, settled, conflicts })
}
