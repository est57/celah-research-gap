//! What AI read in an attached PDF: filling the matrix, and keeping, moving or removing
//! those answers together with the PDF. The researcher's own cells are never replaced.

use crate::error::AppResult;
use crate::fulltext::{ai::Reading, locate::{overlaps, Index}};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

/// Quotes found by AI follow the ones found by rule.
const FIRST_POSITION: usize = 1000;

#[derive(Debug, Serialize)]
pub struct AiCell {
    pub col: String,
    pub text: String,
    pub page: i64,
    pub quote: String,
}

#[derive(Debug, Serialize)]
pub struct AiRead {
    pub model: String,
    pub cells: Vec<AiCell>,
}

pub fn read(conn: &Connection, id: i64) -> AppResult<Option<AiRead>> {
    let model: Option<Option<String>> = conn.query_row("SELECT ai_model FROM paper_pdfs WHERE paper_id = ?1", params![id], |r| r.get(0)).optional()?;
    let Some(model) = model.flatten() else { return Ok(None) };
    let mut stmt = conn.prepare(
        "SELECT col, text, page, quote FROM pdf_ai_cells WHERE paper_id = ?1
         ORDER BY CASE col WHEN 'aim' THEN 0 WHEN 'method' THEN 1 WHEN 'data' THEN 2 WHEN 'result' THEN 3 ELSE 4 END",
    )?;
    let cells = stmt.query_map(params![id], |r| Ok(AiCell { col: r.get(0)?, text: r.get(1)?, page: r.get(2)?, quote: r.get(3)? }))?.collect::<Result<_, _>>()?;
    Ok(Some(AiRead { model, cells }))
}

/// Removes one answer and the matrix cell still showing it.
fn forget_cell(conn: &Connection, id: i64, col: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM paper_matrix WHERE paper_id = ?1 AND col = ?2 AND source = 'ai'
         AND text = (SELECT text FROM pdf_ai_cells WHERE paper_id = ?1 AND col = ?2)",
        params![id, col],
    )?;
    conn.execute("DELETE FROM pdf_ai_cells WHERE paper_id = ?1 AND col = ?2", params![id, col])?;
    Ok(())
}

/// Removes everything AI read in this document's PDF. Call before the PDF row is deleted.
pub fn forget(conn: &Connection, id: i64) -> AppResult<()> {
    let Some(old) = read(conn, id)? else { return Ok(()) };
    for c in &old.cells {
        forget_cell(conn, id, &c.col)?;
    }
    conn.execute("DELETE FROM paper_quotes WHERE paper_id = ?1 AND source = 'ai'", params![id])?;
    conn.execute("UPDATE paper_pdfs SET ai_model = NULL, ai_read_at = NULL WHERE paper_id = ?1", params![id])?;
    // The abstract may be read again.
    conn.execute("DELETE FROM matrix_ai_checked WHERE paper_id = ?1", params![id])?;
    Ok(())
}

/// After another file was attached: answers whose quote is not in it go, the rest stay.
pub fn recheck(conn: &Connection, id: i64, pages: &[String]) -> AppResult<()> {
    let Some(old) = read(conn, id)? else { return Ok(()) };
    let index = Index::new(pages);
    let mut kept = 0;
    for c in &old.cells {
        if let Some((page, _)) = index.find(&c.quote, c.page as usize) {
            conn.execute("UPDATE pdf_ai_cells SET page = ?3 WHERE paper_id = ?1 AND col = ?2", params![id, c.col, page as i64])?;
            kept += 1;
        } else {
            forget_cell(conn, id, &c.col)?;
        }
    }
    let mut stmt = conn.prepare("SELECT position, page, text FROM paper_quotes WHERE paper_id = ?1 AND source = 'ai'")?;
    let notes: Vec<(i64, i64, String)> = stmt.query_map(params![id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<Result<_, _>>()?;
    for (position, page, text) in notes {
        if let Some((page, _)) = index.find(&text, page as usize) {
            conn.execute("UPDATE paper_quotes SET page = ?3 WHERE paper_id = ?1 AND position = ?2", params![id, position, page as i64])?;
            kept += 1;
        } else {
            conn.execute("DELETE FROM paper_quotes WHERE paper_id = ?1 AND position = ?2", params![id, position])?;
        }
    }
    if kept == 0 { forget(conn, id) } else { Ok(()) }
}

/// Stores a reading for a document whose PDF is attached, replacing an earlier one.
/// Returns how many matrix cells were filled and how many the researcher had written.
pub fn save(conn: &Connection, id: i64, reading: &Reading, model: &str) -> AppResult<(usize, usize)> {
    forget(conn, id)?;
    let mut filled = 0;
    for c in &reading.cells {
        conn.execute("INSERT INTO pdf_ai_cells (paper_id, col, text, page, quote) VALUES (?1, ?2, ?3, ?4, ?5)", params![id, c.col, c.text, c.page as i64, c.quote])?;
        filled += conn.execute(
            "INSERT INTO paper_matrix (paper_id, col, text, source, model) VALUES (?1, ?2, ?3, 'ai', ?4)
             ON CONFLICT (paper_id, col) DO UPDATE SET text = excluded.text, model = excluded.model, updated_at = datetime('now') WHERE paper_matrix.source = 'ai'",
            params![id, c.col, c.text, model],
        )?;
    }
    let mut stmt = conn.prepare("SELECT text FROM paper_quotes WHERE paper_id = ?1")?;
    let known: Vec<String> = stmt.query_map(params![id], |r| r.get(0))?.collect::<Result<_, _>>()?;
    for (i, n) in reading.notes.iter().enumerate().filter(|(_, n)| !known.iter().any(|k| overlaps(k, &n.text))) {
        conn.execute(
            "INSERT INTO paper_quotes (paper_id, position, page, kind, text, source) VALUES (?1, ?2, ?3, ?4, ?5, 'ai')",
            params![id, (FIRST_POSITION + i) as i64, n.page as i64, n.kind, n.text],
        )?;
    }
    conn.execute("UPDATE paper_pdfs SET ai_model = ?2, ai_read_at = datetime('now') WHERE paper_id = ?1", params![id, model])?;
    // The full text says more than the abstract, so filling from abstracts skips this document.
    conn.execute("INSERT OR IGNORE INTO matrix_ai_checked (paper_id) VALUES (?1)", params![id])?;
    Ok((filled, reading.cells.len() - filled))
}

/// Hands answers and AI cells of a merged duplicate to the record that takes over its PDF.
pub fn move_to(conn: &Connection, keep: i64, drop: i64) -> AppResult<()> {
    conn.execute("UPDATE pdf_ai_cells SET paper_id = ?1 WHERE paper_id = ?2", params![keep, drop])?;
    conn.execute("UPDATE OR IGNORE paper_matrix SET paper_id = ?1 WHERE paper_id = ?2", params![keep, drop])?;
    conn.execute("UPDATE OR IGNORE matrix_ai_checked SET paper_id = ?1 WHERE paper_id = ?2", params![keep, drop])?;
    Ok(())
}

#[cfg(test)]
#[path = "pdf_ai_tests.rs"]
mod tests;
