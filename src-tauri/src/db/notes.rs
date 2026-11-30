//! The researcher's note and tags on a document, and the details shown beside them.

use crate::error::{AppError, AppResult};
use crate::tr;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

pub const MAX_NOTE: usize = 4_000;
pub const MAX_TAGS: usize = 12;
const MAX_TAG: usize = 40;

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DocDetail {
    pub id: i64,
    pub title: String,
    pub authors: String,
    pub year: Option<i32>,
    pub source_name: Option<String>,
    pub doi: Option<String>,
    pub abstract_text: Option<String>,
    pub keywords: Option<String>,
    pub origin: String,
    pub note: String,
    pub tags: Vec<String>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct TagCount {
    pub tag: String,
    pub n: i64,
}

/// Tags trimmed, case kept, duplicates (ignoring case) dropped. Fails on long, too many,
/// or tags with ";" or control characters.
pub fn clean_tags(raw: &[String]) -> AppResult<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for t in raw.iter().map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty()) {
        if t.chars().count() > MAX_TAG || t.contains(';') || t.chars().any(char::is_control) {
            return Err(AppError::Invalid(tr!("tag maksimal 40 karakter, tanpa titik koma", "a tag is at most 40 characters, without semicolons").into()));
        }
        if !out.iter().any(|o| o.eq_ignore_ascii_case(&t)) {
            out.push(t);
        }
    }
    if out.len() > MAX_TAGS {
        return Err(AppError::Invalid(tr!("maksimal 12 tag per dokumen", "at most 12 tags per document").into()));
    }
    Ok(out)
}

pub fn detail(conn: &Connection, id: i64) -> AppResult<Option<DocDetail>> {
    let row = conn
        .query_row(
            "SELECT p.id, p.title, p.authors, p.year, p.source_name, p.doi, p.abstract, p.keywords, p.origin, COALESCE(n.note, '')
             FROM papers p LEFT JOIN paper_notes n ON n.paper_id = p.id WHERE p.id = ?1",
            params![id],
            |r| Ok(DocDetail {
                id: r.get(0)?, title: r.get(1)?, authors: r.get(2)?, year: r.get(3)?, source_name: r.get(4)?, doi: r.get(5)?,
                abstract_text: r.get(6)?, keywords: r.get(7)?, origin: r.get(8)?, note: r.get(9)?, tags: Vec::new(),
            }),
        )
        .optional()?;
    let Some(mut d) = row else { return Ok(None) };
    let mut stmt = conn.prepare("SELECT tag FROM paper_tags WHERE paper_id = ?1 ORDER BY tag COLLATE NOCASE")?;
    d.tags = stmt.query_map(params![id], |r| r.get(0))?.collect::<Result<_, _>>()?;
    Ok(Some(d))
}

/// Replaces the note and tags of a document. Returns false when the document is unknown.
pub fn save(conn: &mut Connection, id: i64, note: &str, tags: &[String]) -> AppResult<bool> {
    let tx = conn.transaction()?;
    if !tx.query_row("SELECT EXISTS (SELECT 1 FROM papers WHERE id = ?1)", params![id], |r| r.get::<_, bool>(0))? {
        return Ok(false);
    }
    if note.is_empty() {
        tx.execute("DELETE FROM paper_notes WHERE paper_id = ?1", params![id])?;
    } else {
        tx.execute(
            "INSERT INTO paper_notes (paper_id, note) VALUES (?1, ?2)
             ON CONFLICT(paper_id) DO UPDATE SET note = excluded.note, updated_at = datetime('now')",
            params![id, note],
        )?;
    }
    tx.execute("DELETE FROM paper_tags WHERE paper_id = ?1", params![id])?;
    for tag in tags {
        tx.execute("INSERT INTO paper_tags (paper_id, tag) VALUES (?1, ?2)", params![id, tag])?;
    }
    tx.commit()?;
    Ok(true)
}

/// Every tag in use with its document count, most used first.
pub fn all_tags(conn: &Connection) -> AppResult<Vec<TagCount>> {
    let mut stmt = conn.prepare("SELECT tag, COUNT(*) FROM paper_tags GROUP BY tag ORDER BY COUNT(*) DESC, tag COLLATE NOCASE LIMIT 200")?;
    let rows = stmt.query_map([], |r| Ok(TagCount { tag: r.get(0)?, n: r.get(1)? }))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

#[cfg(test)]
#[path = "notes_tests.rs"]
mod tests;
