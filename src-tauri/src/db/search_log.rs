//! Every search query with its parameters and per-source results, for replication.

use crate::error::AppResult;
use rusqlite::{params, Connection};
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoggedSearch {
    pub query: String,
    pub sources: String,
    pub year_from: i32,
    pub year_to: i32,
    pub doc_type: Option<String>,
    pub max_results: u32,
    pub results: String,
    pub at: String,
}

pub fn record(conn: &Connection, s: &LoggedSearch) -> AppResult<()> {
    conn.execute(
        "INSERT INTO search_log (query, sources, year_from, year_to, doc_type, max_results, results) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![s.query, s.sources, s.year_from, s.year_to, s.doc_type, s.max_results, s.results],
    )?;
    Ok(())
}
