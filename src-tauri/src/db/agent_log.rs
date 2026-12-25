//! Audit trail of the research agent: one row per tool call, with its outcome.

use crate::error::AppResult;
use rusqlite::{params, Connection};

/// `approved` is None for tools that need no approval.
pub fn record(conn: &Connection, run: &str, tool: &str, arguments: &str, outcome: &str, approved: Option<bool>, model: &str) -> AppResult<()> {
    let args: String = arguments.chars().take(4000).collect();
    let out: String = outcome.chars().take(1000).collect();
    conn.execute(
        "INSERT INTO agent_steps (run_id, tool, arguments, outcome, approved, model) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![run, tool, args, out, approved, model],
    )?;
    Ok(())
}
