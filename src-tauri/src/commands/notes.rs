//! A document's details with the researcher's note and tags.

use crate::db::notes::{self, DocDetail, TagCount, MAX_NOTE};
use crate::error::{AppError, AppResult};
use crate::{tr, AppState};
use tauri::State;

#[tauri::command(async)]
pub fn document_detail(state: State<'_, AppState>, id: i64) -> AppResult<Option<DocDetail>> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    notes::detail(&conn, id)
}

#[tauri::command(async)]
pub fn save_document_note(state: State<'_, AppState>, id: i64, note: String, tags: Vec<String>) -> AppResult<bool> {
    let note = note.trim();
    if note.chars().count() > MAX_NOTE || note.chars().any(|c| c.is_control() && c != '\n' && c != '\t') {
        return Err(AppError::Invalid(tr!("catatan maksimal 4.000 karakter", "a note is at most 4,000 characters").into()));
    }
    if tags.len() > 50 {
        return Err(AppError::Invalid(tr!("terlalu banyak tag", "too many tags").into()));
    }
    let tags = notes::clean_tags(&tags)?;
    let mut conn = state.db.lock().map_err(|_| AppError::Internal)?;
    notes::save(&mut conn, id, note, &tags)
}

#[tauri::command(async)]
pub fn document_tags(state: State<'_, AppState>) -> AppResult<Vec<TagCount>> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    notes::all_tags(&conn)
}
