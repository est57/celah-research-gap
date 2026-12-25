//! Attaching a PDF to a document. The window opens the file and reads its text with pdf.js,
//! where a damaged file cannot stop the app; only text arrives here, and it is checked.

use crate::db::pdf_ai;
use crate::db::pdf_quotes::{self, Candidate, PdfInfo};
use crate::error::{AppError, AppResult};
use crate::fulltext::{self, matching::{self, Match}};
use crate::{text, tr, AppState};
use serde::Serialize;
use tauri::State;

const MAX_NAME: usize = 200;

#[tauri::command(async)]
pub fn document_pdf(state: State<'_, AppState>, id: i64) -> AppResult<Option<PdfInfo>> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    pdf_quotes::info(&conn, id)
}

/// Finds the quotes in `pages` and stores them; the text itself is not kept. What AI read
/// in an earlier file stays when this one says the same. `title` is the document the window
/// showed: reading the PDF took a while, and `id` may name another document by now.
#[tauri::command(async)]
pub fn attach_pdf_text(state: State<'_, AppState>, id: i64, title: String, file_name: String, pages: Vec<String>) -> AppResult<Option<PdfInfo>> {
    fulltext::check(&pages)?;
    let name = text::clean(&file_name, MAX_NAME);
    let quotes = fulltext::quotes(&pages);
    let mut conn = state.db.lock().map_err(|_| AppError::Internal)?;
    if pdf_quotes::title(&conn, id)?.as_deref() != Some(title.as_str()) {
        return Err(AppError::Invalid(tr!("dokumen ini tidak ada lagi di proyek yang terbuka; PDF tidak dilampirkan", "this document is no longer in the open project; the PDF was not attached").into()));
    }
    let tx = conn.transaction()?;
    pdf_quotes::write(&tx, id, &name, pages.len(), fulltext::title_found(&title, &pages), &quotes)?;
    pdf_ai::recheck(&tx, id, &pages)?;
    tx.commit()?;
    pdf_quotes::info(&conn, id)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfMatch {
    /// "attached", "exists" (that document already has a PDF), "unsure" or "none".
    pub status: &'static str,
    /// The document found, or the ones to choose from.
    pub candidates: Vec<Candidate>,
    pub quotes: usize,
}

/// Attaches a PDF to the document it belongs to, when that is certain and it has no other yet.
/// Otherwise nothing is stored and the researcher decides.
#[tauri::command(async)]
pub fn match_pdf_text(state: State<'_, AppState>, file_name: String, pages: Vec<String>) -> AppResult<PdfMatch> {
    fulltext::check(&pages)?;
    let name = text::clean(&file_name, MAX_NAME);
    let mut conn = state.db.lock().map_err(|_| AppError::Internal)?;
    let id = match matching::find(&pages, &pdf_quotes::collection(&conn)?) {
        Match::Sure(id) => id,
        Match::Unsure(ids) => {
            let candidates = ids.iter().map(|id| pdf_quotes::candidate(&conn, *id)).collect::<AppResult<Vec<_>>>()?;
            return Ok(PdfMatch { status: if ids.is_empty() { "none" } else { "unsure" }, candidates, quotes: 0 });
        }
    };
    let found = pdf_quotes::candidate(&conn, id)?;
    // The same file again is not a conflict: it is how a PDF attached earlier gets read by AI.
    if found.has_pdf && !pdf_quotes::same_file(&conn, id, &name, pages.len())? {
        return Ok(PdfMatch { status: "exists", candidates: vec![found], quotes: 0 });
    }
    let quotes = fulltext::quotes(&pages);
    let tx = conn.transaction()?;
    pdf_quotes::write(&tx, id, &name, pages.len(), true, &quotes)?;
    pdf_ai::recheck(&tx, id, &pages)?;
    tx.commit()?;
    Ok(PdfMatch { status: "attached", candidates: vec![found], quotes: quotes.len() })
}

#[tauri::command(async)]
pub fn remove_pdf(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let mut conn = state.db.lock().map_err(|_| AppError::Internal)?;
    pdf_quotes::remove(&mut conn, id)
}
