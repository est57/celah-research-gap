//! Stored deep checks of gaps, one per gap key; a new check replaces the old one.

use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection, OptionalExtension};

pub fn save<T: serde::Serialize>(conn: &Connection, key: &str, result: &T, model: &str) -> AppResult<()> {
    let json = serde_json::to_string(result).map_err(|_| AppError::Internal)?;
    conn.execute(
        "INSERT INTO gap_deep_checks (gap_key, result, model) VALUES (?1, ?2, ?3)
         ON CONFLICT(gap_key) DO UPDATE SET result = excluded.result, model = excluded.model, created_at = datetime('now')",
        params![key, json, model],
    )?;
    Ok(())
}

/// The stored JSON of a gap's last deep check, if any.
pub fn get(conn: &Connection, key: &str) -> AppResult<Option<serde_json::Value>> {
    let text: Option<String> = conn.query_row("SELECT result FROM gap_deep_checks WHERE gap_key = ?1", params![key], |r| r.get(0)).optional()?;
    Ok(text.and_then(|t| serde_json::from_str(&t).ok()))
}

/// The model that made a gap's last check, if that was recorded.
pub fn model(conn: &Connection, key: &str) -> AppResult<Option<String>> {
    Ok(conn.query_row("SELECT model FROM gap_deep_checks WHERE gap_key = ?1", params![key], |r| r.get(0)).optional()?.flatten())
}
