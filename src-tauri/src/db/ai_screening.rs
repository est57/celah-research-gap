//! AI screening suggestions: the inclusion criteria, the documents still waiting for a
//! suggestion, and storing what came back. Suggestions only advise; the researcher's
//! Include or Exclude in `screening` is the decision every analysis follows.

use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection, OptionalExtension};

pub const MAX_CRITERIA: usize = 3000;
pub const MAX_REASON: usize = 300;
pub const SUGGESTIONS: [&str; 3] = ["include", "exclude", "unsure"];

pub fn criteria(conn: &Connection) -> AppResult<String> {
    Ok(conn.query_row("SELECT text FROM screening_criteria WHERE id = 1", [], |r| r.get(0)).optional()?.unwrap_or_default())
}

/// Saves the criteria; when they change, earlier suggestions no longer apply and are removed.
pub fn set_criteria(conn: &Connection, raw: &str) -> AppResult<String> {
    let text = raw.trim();
    if text.chars().count() < 10 || text.chars().count() > MAX_CRITERIA || text.chars().any(|c| c.is_control() && c != '\n') {
        return Err(AppError::Invalid(crate::tr!(format!("tulis kriteria 10 sampai {MAX_CRITERIA} karakter"), format!("write criteria of 10 to {MAX_CRITERIA} characters"))));
    }
    if criteria(conn)? != text {
        conn.execute("INSERT INTO screening_criteria (id, text) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET text = excluded.text, updated_at = datetime('now')", params![text])?;
        conn.execute("DELETE FROM screening_ai", [])?;
    }
    Ok(text.to_string())
}

const WAITING: &str = "FROM papers p WHERE NOT EXISTS (SELECT 1 FROM screening s WHERE s.paper_id = p.id)
     AND NOT EXISTS (SELECT 1 FROM screening_ai a WHERE a.paper_id = p.id)";

pub fn remaining(conn: &Connection) -> AppResult<i64> {
    Ok(conn.query_row(&format!("SELECT COUNT(*) {WAITING}"), [], |r| r.get(0))?)
}

/// (id, title, abstract) of unscreened documents without a suggestion, oldest id first.
pub fn waiting(conn: &Connection, limit: i64) -> AppResult<Vec<(i64, String, String)>> {
    let mut stmt = conn.prepare(&format!("SELECT p.id, p.title, substr(COALESCE(p.abstract, ''), 1, 1500) {WAITING} ORDER BY p.id LIMIT ?1"))?;
    let rows = stmt.query_map(params![limit], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Stores suggestions for documents of `asked`; anything else in the reply is ignored.
pub fn save(conn: &mut Connection, model: &str, asked: &[i64], items: &[(i64, String, String)]) -> AppResult<usize> {
    let tx = conn.transaction()?;
    let mut saved = 0;
    {
        let mut put = tx.prepare_cached(
            "INSERT INTO screening_ai (paper_id, suggestion, reason, model) SELECT id, ?2, ?3, ?4 FROM papers WHERE id = ?1
             ON CONFLICT(paper_id) DO UPDATE SET suggestion = excluded.suggestion, reason = excluded.reason, model = excluded.model, created_at = datetime('now')",
        )?;
        for (id, suggestion, reason) in items {
            if !asked.contains(id) || !SUGGESTIONS.contains(&suggestion.as_str()) {
                continue;
            }
            let reason: String = reason.chars().filter(|c| !c.is_control()).take(MAX_REASON).collect();
            saved += put.execute(params![id, suggestion, reason, model])?;
        }
    }
    tx.commit()?;
    Ok(saved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{insert::insert_many, open_memory, papers::NewPaper};

    #[test]
    fn keeps_suggestions_for_the_current_criteria_only() {
        let mut conn = open_memory();
        let p = |id: &str| NewPaper { ext_id: id.into(), title: format!("Cough {id}"), ..Default::default() };
        insert_many(&mut conn, &[p("a"), p("b")], "Test").unwrap();
        set_criteria(&conn, "Studies on tuberculosis cough audio").unwrap();
        let todo = waiting(&conn, 10).unwrap();
        let ids: Vec<i64> = todo.iter().map(|t| t.0).collect();
        let reply = vec![(ids[0], "include".to_string(), "On topic".to_string()), (999, "include".into(), "x".into()), (ids[1], "maybe".into(), "x".into())];
        assert_eq!(save(&mut conn, "m", &ids, &reply).unwrap(), 1, "unknown ids and labels are dropped");
        assert_eq!(remaining(&conn).unwrap(), 1);
        set_criteria(&conn, "Studies on tuberculosis cough audio").unwrap();
        assert_eq!(remaining(&conn).unwrap(), 1, "same criteria keep suggestions");
        set_criteria(&conn, "Only randomized trials of cough audio").unwrap();
        assert_eq!(remaining(&conn).unwrap(), 2, "new criteria clear them");
        assert!(set_criteria(&conn, "short").is_err());
    }
}
