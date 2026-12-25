//! Screening by two researchers without a server: the first one sends a file with the
//! documents (never the decisions), the second one sends back a file with decisions.

pub mod file;
pub mod first;
pub mod second;
pub mod state;
#[cfg(test)]
mod tests;

use crate::error::AppResult;
use rusqlite::{Connection, OptionalExtension};

/// More would make a file no second researcher can finish.
pub const MAX_DOCS: usize = 20_000;

pub struct Set {
    pub token: String,
    pub role: String,
    pub share: i64,
}

pub fn set(conn: &Connection) -> AppResult<Option<Set>> {
    Ok(conn.query_row("SELECT token, role, share FROM main.dual_set", [], |r| Ok(Set { token: r.get(0)?, role: r.get(1)?, share: r.get(2)? })).optional()?)
}

/// Gives the kept document of a merge the place of the removed one, unless it has its own.
pub fn move_to(conn: &Connection, keep: i64, drop: i64) -> AppResult<()> {
    conn.execute(
        "UPDATE dual_docs SET paper_id = ?1 WHERE paper_id = ?2 AND NOT EXISTS (SELECT 1 FROM dual_docs WHERE paper_id = ?1)",
        [keep, drop],
    )?;
    Ok(())
}
