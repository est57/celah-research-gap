//! The researcher's own marks on workflow steps: "done" regardless of the counted state,
//! and a short note. A step without a row follows the counted state.

use crate::error::{AppError, AppResult};
use crate::tr;
use rusqlite::{params, Connection};
use serde::Serialize;

pub const MAX_NOTE: usize = 300;

#[derive(Serialize, Debug, PartialEq)]
pub struct Mark {
    pub step: i64,
    pub done: bool,
    pub note: String,
}

pub fn list(conn: &Connection) -> AppResult<Vec<Mark>> {
    let mut stmt = conn.prepare("SELECT step, done, note FROM workflow_marks ORDER BY step")?;
    let rows = stmt.query_map([], |r| Ok(Mark { step: r.get(0)?, done: r.get(1)?, note: r.get(2)? }))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Sets the mark of `step` (0-9). A step neither marked done nor noted is cleared.
pub fn set(conn: &Connection, step: i64, done: bool, note: &str) -> AppResult<()> {
    let note = note.trim();
    if !(0..=9).contains(&step) || note.chars().count() > MAX_NOTE || note.chars().any(char::is_control) {
        return Err(AppError::Invalid(tr!("langkah atau catatan tidak sah (maksimal 300 karakter)", "invalid step or note (at most 300 characters)").into()));
    }
    if !done && note.is_empty() {
        conn.execute("DELETE FROM workflow_marks WHERE step = ?1", params![step])?;
    } else {
        conn.execute(
            "INSERT INTO workflow_marks (step, done, note) VALUES (?1, ?2, ?3)
             ON CONFLICT(step) DO UPDATE SET done = excluded.done, note = excluded.note, updated_at = datetime('now')",
            params![step, done, note],
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{list, set, Mark};
    use crate::db::open_memory;

    #[test]
    fn marks_are_set_and_cleared() {
        let conn = open_memory();
        set(&conn, 1, true, " skrining selesai ").unwrap();
        set(&conn, 3, false, "tunggu pembimbing").unwrap();
        assert_eq!(list(&conn).unwrap()[0], Mark { step: 1, done: true, note: "skrining selesai".into() });
        set(&conn, 1, false, "").unwrap();
        assert_eq!(list(&conn).unwrap().len(), 1);
        assert!(set(&conn, 10, true, "").is_err());
        assert!(set(&conn, 0, true, &"x".repeat(301)).is_err());
    }
}
