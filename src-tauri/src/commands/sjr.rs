use super::with_analysis;
use crate::analysis::quartiles::{self, Quartiles};
use crate::db::sjr::{self, SjrStatus};
use crate::error::{AppError, AppResult};
use crate::import;
use crate::AppState;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

/// Opens the native file picker from the backend and replaces the stored SJR list with
/// the chosen Scimago download. Returns None when the dialog is cancelled.
#[tauri::command(async)]
pub fn import_sjr(app: AppHandle, state: State<'_, AppState>) -> AppResult<Option<SjrStatus>> {
    let picked = app
        .dialog()
        .file()
        .set_title(crate::tr!("Impor data SJR dari scimagojr.com", "Import SJR data from scimagojr.com"))
        .add_filter(crate::tr!("Data SJR (CSV)", "SJR data (CSV)"), &["csv"])
        .blocking_pick_file();
    let Some(picked) = picked else { return Ok(None) };
    let path = picked.into_path().map_err(|_| AppError::Invalid(crate::tr!("lokasi file tidak didukung", "unsupported file location").into()))?;
    let (journals, year) = import::sjr::parse(&import::read_text(&path)?)?;
    let mut conn = state.db.lock().map_err(|_| AppError::Internal)?;
    sjr::replace(&mut conn, &journals, year).map(Some)
}

#[tauri::command(async)]
pub fn clear_sjr(state: State<'_, AppState>) -> AppResult<SjrStatus> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    sjr::clear(&conn)?;
    sjr::status(&conn)
}

/// Documents per journal quartile in the (filtered) collection.
#[tauri::command(async)]
pub fn quartiles(state: State<'_, AppState>) -> AppResult<Quartiles> {
    with_analysis(&state, quartiles::compute)
}

/// Journals that publish work on the accepted gaps, ranked as submission targets.
/// Takes no input from the frontend; it reads only the (filtered) collection.
#[tauri::command(async)]
pub fn journal_targets(state: State<'_, AppState>) -> AppResult<crate::analysis::journals::JournalTargets> {
    with_analysis(&state, crate::analysis::journals::compute)
}

/// Authors who publish on the gap with `key`. The key is checked for length and charset.
#[tauri::command(async)]
pub fn gap_collaborators(state: State<'_, AppState>, key: String) -> AppResult<crate::analysis::collaborators::Collaborators> {
    if key.is_empty() || key.len() > 300 || key.chars().any(char::is_control) {
        return Err(crate::error::AppError::Invalid(crate::tr!("kunci celah tidak sah", "invalid gap key").into()));
    }
    with_analysis(&state, |conn| crate::analysis::collaborators::compute(conn, &key))
}
