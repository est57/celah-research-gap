//! Moving a project between computers: export it as one file, import such a file as a
//! new project. Paths come only from native dialogs, never from the frontend.

use super::export::{ask_path, file_name};
use crate::error::{AppError, AppResult};
use crate::export::{self, restore};
use crate::projects::{self, ProjectInfo};
use crate::AppState;

use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

/// Saves a copy of project `id` (open or not) as a `.celah` file. None when cancelled.
#[tauri::command(async)]
pub fn export_project(app: AppHandle, state: State<'_, AppState>, id: String) -> AppResult<Option<String>> {
    let r = projects::load(&state.data_dir);
    let name = r.names.get(&id).cloned().ok_or_else(|| AppError::Invalid(crate::tr!("proyek tidak dikenal", "unknown project").into()))?;
    let stem: String = crate::analysis::gaps::model::slug(&name);
    let file = format!("{}.celah", if stem.is_empty() { "proyek" } else { &stem });
    let Some(path) = ask_path(&app, crate::tr!("Ekspor proyek", "Export project"), file, crate::tr!("Proyek Celah", "Celah project"), "celah")? else {
        return Ok(None);
    };
    if id == r.current {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        export::backup_portable(&conn, &path)?;
    } else {
        // Read-write: the plain copy is written through an attached file.
        let conn = crate::db::crypt::open_rw(&projects::path_of(&state.data_dir, &id)?)?;
        export::backup_portable(&conn, &path)?;
    }
    Ok(Some(file_name(&path)))
}

/// Adds a project from a `.celah` file (or a Celah backup); the open project stays open.
/// Resolves to the updated list, or None when cancelled.
#[tauri::command(async)]
pub fn import_project(app: AppHandle, state: State<'_, AppState>) -> AppResult<Option<Vec<ProjectInfo>>> {
    let picked = app.dialog().file().set_title(crate::tr!("Impor proyek", "Import project"))
        .add_filter(crate::tr!("Proyek Celah", "Celah project"), &["celah", "sqlite", "db"]).blocking_pick_file();
    let Some(picked) = picked else { return Ok(None) };
    let path = picked.into_path().map_err(|_| AppError::Invalid(crate::tr!("lokasi file tidak didukung", "unsupported file location").into()))?;
    restore::inspect(&path)?;
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let name: String = stem.replace(['-', '_'], " ").chars().filter(|c| !c.is_control()).take(60).collect();
    let name = if name.trim().is_empty() { crate::tr!("Proyek impor", "Imported project").to_string() } else { name };
    let mut r = projects::load(&state.data_dir);
    projects::create_from(&state.data_dir, &mut r, &name, Some(&path))?;
    Ok(Some(projects::list(&state.data_dir, &r)))
}
