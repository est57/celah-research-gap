use super::export::{ask_path, file_name};
use crate::error::{AppError, AppResult};
use crate::{export, projects, tr, AppState};
use tauri::{AppHandle, State};

/// Builds the replication package (.zip) and saves it through the native dialog.
/// Resolves to the file name, or None when cancelled.
#[tauri::command(async)]
pub fn export_replication(app: AppHandle, state: State<'_, AppState>) -> AppResult<Option<String>> {
    let r = projects::load(&state.data_dir);
    let project = r.names.get(&r.current).cloned().unwrap_or_default();
    let bytes = {
        // Same lock order as switching projects: main connection first, then analysis.
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        let mut analysis = state.analysis.lock().map_err(|_| AppError::Internal)?;
        export::replication::build(&conn, analysis.prepare()?, &project)?
    };
    let date: String = local_date(&state)?;
    let name = tr!(format!("celah-replikasi-{date}.zip"), format!("celah-replication-{date}.zip"));
    let Some(path) = ask_path(&app, tr!("Simpan paket replikasi", "Save replication package"), name, "ZIP", "zip")? else { return Ok(None) };
    std::fs::write(&path, bytes).map_err(|_| AppError::Invalid(tr!("file tidak bisa disimpan di lokasi itu", "the file cannot be saved there").into()))?;
    Ok(Some(file_name(&path)))
}

fn local_date(state: &AppState) -> AppResult<String> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    Ok(conn.query_row("SELECT date('now', 'localtime')", [], |r| r.get(0))?)
}
