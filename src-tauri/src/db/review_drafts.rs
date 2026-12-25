//! Saved literature-review drafts. A draft for a topic title replaces the earlier one.

use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection};
use serde::Serialize;

pub const MAX_TITLE: usize = 120;
const MAX_DRAFTS: i64 = 40;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedDraft {
    pub id: i64,
    pub title: String,
    pub paragraphs: Vec<String>,
    pub references: Vec<String>,
    pub created_at: String,
}

pub fn save(conn: &Connection, raw_title: &str, paragraphs: &[String], references: &[String], model: &str) -> AppResult<()> {
    let title: String = raw_title.trim().chars().filter(|c| !c.is_control()).take(MAX_TITLE).collect();
    if title.is_empty() {
        return Err(AppError::Invalid(crate::tr!("judul draf kosong", "the draft title is empty").into()));
    }
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM review_drafts WHERE title <> ?1", params![title], |r| r.get(0))?;
    if count >= MAX_DRAFTS {
        return Err(AppError::Invalid(crate::tr!("paling banyak 40 draf; hapus yang tidak dipakai", "at most 40 drafts; delete ones you no longer use").into()));
    }
    let json = |v: &[String]| serde_json::to_string(v).map_err(|_| AppError::Internal);
    conn.execute(
        "INSERT INTO review_drafts (title, paragraphs, refs, model) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(title) DO UPDATE SET paragraphs = excluded.paragraphs, refs = excluded.refs, model = excluded.model, created_at = datetime('now')",
        params![title, json(paragraphs)?, json(references)?, model],
    )?;
    Ok(())
}

pub fn list(conn: &Connection) -> AppResult<Vec<SavedDraft>> {
    let mut stmt = conn.prepare("SELECT id, title, paragraphs, refs, created_at FROM review_drafts ORDER BY id")?;
    let rows = stmt.query_map([], |r| {
        let (p, f): (String, String) = (r.get(2)?, r.get(3)?);
        Ok(SavedDraft { id: r.get(0)?, title: r.get(1)?, paragraphs: serde_json::from_str(&p).unwrap_or_default(), references: serde_json::from_str(&f).unwrap_or_default(), created_at: r.get(4)? })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn delete(conn: &Connection, id: i64) -> AppResult<bool> {
    Ok(conn.execute("DELETE FROM review_drafts WHERE id = ?1", params![id])? > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_draft_for_a_topic_replaces_the_old_one() {
        let conn = crate::db::open_memory();
        save(&conn, "Federated TinyML", &["one".into()], &["A (2020). T.".into()], "m").unwrap();
        save(&conn, "Federated TinyML", &["two".into()], &[], "m").unwrap();
        save(&conn, "Pose", &["p".into()], &[], "m").unwrap();
        let all = list(&conn).unwrap();
        assert_eq!((all.len(), all[0].paragraphs[0].as_str()), (2, "two"));
        assert!(save(&conn, "  ", &[], &[], "m").is_err());
        assert!(delete(&conn, all[1].id).unwrap());
    }
}
