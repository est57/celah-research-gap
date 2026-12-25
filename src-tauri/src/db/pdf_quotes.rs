//! Quotes from attached PDFs: storing, showing and reading them for the gap analysis.

use super::pdf_ai::{self, AiRead};
use crate::error::AppResult;
use crate::fulltext::{matching::Known, Quote};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StoredQuote {
    pub page: i64,
    /// "gap" or "limitation".
    pub kind: String,
    pub text: String,
    /// "rule" (found by its wording) or "ai".
    pub source: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfInfo {
    pub file_name: String,
    pub pages: i64,
    /// False when the document's title was not found on the first pages.
    pub title_found: bool,
    pub quotes: Vec<StoredQuote>,
    /// What AI read in this PDF, when it has.
    pub ai: Option<AiRead>,
}

pub fn title(conn: &Connection, id: i64) -> AppResult<Option<String>> {
    Ok(conn.query_row("SELECT title FROM papers WHERE id = ?1", params![id], |r| r.get(0)).optional()?)
}

/// Every document, for finding the one a PDF belongs to.
pub fn collection(conn: &Connection) -> AppResult<Vec<Known>> {
    let mut stmt = conn.prepare("SELECT id, doi, title FROM papers ORDER BY id")?;
    let rows = stmt.query_map([], |r| Ok(Known { id: r.get(0)?, doi: r.get(1)?, title: r.get(2)? }))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub id: i64,
    pub title: String,
    pub year: Option<i32>,
    pub has_pdf: bool,
    /// AI has read its PDF.
    pub ai_read: bool,
}

pub fn candidate(conn: &Connection, id: i64) -> AppResult<Candidate> {
    let sql = "SELECT id, title, year, EXISTS (SELECT 1 FROM paper_pdfs WHERE paper_id = papers.id),
        EXISTS (SELECT 1 FROM paper_pdfs WHERE paper_id = papers.id AND ai_model IS NOT NULL) FROM papers WHERE id = ?1";
    Ok(conn.query_row(sql, params![id], |r| Ok(Candidate { id: r.get(0)?, title: r.get(1)?, year: r.get(2)?, has_pdf: r.get(3)?, ai_read: r.get(4)? }))?)
}

/// The document's PDF has this name and length, so the same file was chosen again.
pub fn same_file(conn: &Connection, id: i64, file_name: &str, pages: usize) -> AppResult<bool> {
    let sql = "SELECT EXISTS (SELECT 1 FROM paper_pdfs WHERE paper_id = ?1 AND file_name = ?2 AND pages = ?3)";
    Ok(conn.query_row(sql, params![id, file_name, pages as i64], |r| r.get(0))?)
}

#[cfg(test)]
pub fn save(conn: &mut Connection, id: i64, file_name: &str, pages: usize, title_found: bool, quotes: &[Quote]) -> AppResult<()> {
    let tx = conn.transaction()?;
    write(&tx, id, file_name, pages, title_found, quotes)?;
    tx.commit()?;
    Ok(())
}

/// Replaces the quotes found by rule. What AI read before stays; see `pdf_ai`.
pub fn write(conn: &Connection, id: i64, file_name: &str, pages: usize, title_found: bool, quotes: &[Quote]) -> AppResult<()> {
    conn.execute("DELETE FROM paper_quotes WHERE paper_id = ?1 AND source = 'rule'", params![id])?;
    conn.execute(
        "INSERT INTO paper_pdfs (paper_id, file_name, pages, title_found) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(paper_id) DO UPDATE SET file_name = excluded.file_name, pages = excluded.pages,
            title_found = excluded.title_found, attached_at = datetime('now')",
        params![id, file_name, pages as i64, title_found],
    )?;
    for (i, q) in quotes.iter().enumerate() {
        conn.execute("INSERT INTO paper_quotes (paper_id, position, page, kind, text) VALUES (?1, ?2, ?3, ?4, ?5)", params![id, i as i64, q.page as i64, q.kind, q.text])?;
    }
    Ok(())
}

pub fn remove(conn: &mut Connection, id: i64) -> AppResult<()> {
    let tx = conn.transaction()?;
    pdf_ai::forget(&tx, id)?;
    tx.execute("DELETE FROM paper_quotes WHERE paper_id = ?1", params![id])?;
    tx.execute("DELETE FROM paper_pdfs WHERE paper_id = ?1", params![id])?;
    tx.commit()?;
    Ok(())
}

pub fn info(conn: &Connection, id: i64) -> AppResult<Option<PdfInfo>> {
    let row = conn
        .query_row("SELECT file_name, pages, title_found FROM paper_pdfs WHERE paper_id = ?1", params![id], |r| {
            Ok(PdfInfo { file_name: r.get(0)?, pages: r.get(1)?, title_found: r.get(2)?, quotes: Vec::new(), ai: None })
        })
        .optional()?;
    let Some(mut info) = row else { return Ok(None) };
    let mut stmt = conn.prepare("SELECT page, kind, text, source FROM paper_quotes WHERE paper_id = ?1 ORDER BY page, position")?;
    info.quotes = stmt.query_map(params![id], |r| Ok(StoredQuote { page: r.get(0)?, kind: r.get(1)?, text: r.get(2)?, source: r.get(3)? }))?.collect::<Result<_, _>>()?;
    info.ai = pdf_ai::read(conn, id)?;
    Ok(Some(info))
}

/// Every stored quote by document, open questions before limitations.
pub fn all(conn: &Connection) -> AppResult<HashMap<i64, Vec<StoredQuote>>> {
    let mut stmt = conn.prepare("SELECT paper_id, page, kind, text, source FROM paper_quotes ORDER BY paper_id, kind, page, position")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, StoredQuote { page: r.get(1)?, kind: r.get(2)?, text: r.get(3)?, source: r.get(4)? })))?;
    let mut out: HashMap<i64, Vec<StoredQuote>> = HashMap::new();
    for row in rows {
        let (id, q) = row?;
        out.entry(id).or_default().push(q);
    }
    Ok(out)
}

/// Hands the PDF of a merged duplicate to the record kept, unless that has its own.
pub fn move_to(conn: &Connection, keep: i64, drop: i64) -> AppResult<()> {
    if info(conn, keep)?.is_none() {
        conn.execute("UPDATE paper_pdfs SET paper_id = ?1 WHERE paper_id = ?2", params![keep, drop])?;
        conn.execute("UPDATE paper_quotes SET paper_id = ?1 WHERE paper_id = ?2", params![keep, drop])?;
        pdf_ai::move_to(conn, keep, drop)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_memory;

    #[test]
    fn replaces_moves_and_removes_quotes() {
        let mut conn = open_memory();
        for id in [1, 2] {
            conn.execute("INSERT INTO papers (id, ext_id, title, origin) VALUES (?1, ?2, 'T', 'X')", params![id, format!("x:{id}")]).unwrap();
        }
        let q = |page, kind, text: &str| Quote { page, kind, text: text.into() };
        save(&mut conn, 1, "old.pdf", 3, false, &[q(1, "gap", "old")]).unwrap();
        save(&mut conn, 1, "a.pdf", 9, true, &[q(4, "limitation", "L"), q(7, "gap", "G")]).unwrap();
        let i = info(&conn, 1).unwrap().unwrap();
        assert_eq!((i.file_name.as_str(), i.pages, i.title_found, i.quotes.len()), ("a.pdf", 9, true, 2));
        assert_eq!(all(&conn).unwrap()[&1][0].text, "G", "open questions come first");
        assert!(same_file(&conn, 1, "a.pdf", 9).unwrap() && !same_file(&conn, 1, "a.pdf", 8).unwrap() && !same_file(&conn, 2, "a.pdf", 9).unwrap());
        assert!(!candidate(&conn, 1).unwrap().ai_read);
        crate::db::duplicates::merge(&mut conn, 2, 1).unwrap();
        assert_eq!(info(&conn, 2).unwrap().unwrap().quotes.len(), 2, "the kept record takes the PDF over");
        remove(&mut conn, 2).unwrap();
        assert!(info(&conn, 2).unwrap().is_none() && all(&conn).unwrap().is_empty());
    }
}
