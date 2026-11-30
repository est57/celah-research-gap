//! Own themes: literature the researcher uploads to compare with the collection.

use super::with_analysis;
use crate::analysis::own_theme::{self, ThemeFit};
use crate::db::own_themes;
use crate::error::{AppError, AppResult};
use crate::{import, text::clean, tr, AppState};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

/// Opens the file picker from the backend, reads the export, and keeps only its main terms.
/// The documents are not added to the collection. None when the dialog is cancelled.
#[tauri::command(async)]
pub fn import_own_theme(app: AppHandle, state: State<'_, AppState>) -> AppResult<Option<i64>> {
    let picked = app
        .dialog()
        .file()
        .set_title(tr!("Pilih literatur tema Anda", "Choose your theme's literature"))
        .add_filter(tr!("Ekspor bibliografi", "Bibliography export"), &["ris", "bib", "csv", "txt", "nbib"])
        .blocking_pick_file();
    let Some(picked) = picked else { return Ok(None) };
    let path = picked.into_path().map_err(|_| AppError::Invalid(tr!("lokasi file tidak didukung", "unsupported file location").into()))?;
    let text = import::read_text(&path)?;
    let papers = import::parse(import::detect(&path, &text)?, &text);
    if papers.is_empty() {
        return Err(AppError::Invalid(tr!("tidak ada rekaman yang bisa dibaca di file ini", "no readable records in this file").into()));
    }
    let name = path.file_stem().and_then(|s| s.to_str()).map(|s| clean(&s.replace(['_', '-'], " "), 80)).filter(|s| !s.is_empty())
        .unwrap_or_else(|| tr!("Tema saya", "My theme").into());
    let terms = own_themes::top_terms(&papers);
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    own_themes::save(&conn, &name, &terms, papers.len()).map(Some)
}

/// Every own theme with its fit in the (filtered) collection.
#[tauri::command(async)]
pub fn own_themes(state: State<'_, AppState>) -> AppResult<Vec<ThemeFit>> {
    let themes = {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        own_themes::list(&conn)?
    };
    with_analysis(&state, |conn| own_theme::fit(conn, themes))
}

#[tauri::command(async)]
pub fn delete_own_theme(state: State<'_, AppState>, id: i64) -> AppResult<bool> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    own_themes::delete(&conn, id)
}
