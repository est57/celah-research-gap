//! Screening by two researchers: files are chosen and written in the backend, so the
//! frontend never holds a path.

use super::export::{ask_path, file_name, Saved};
use crate::dual::file::{self, Body};
use crate::dual::state::{self, DualState};
use crate::dual::{first, second};
use crate::error::{AppError, AppResult};
use crate::{import, tr, AppState};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

#[derive(Serialize)]
pub struct Opened {
    /// "task" (documents from a colleague) or "result" (their decisions).
    kind: &'static str,
    count: usize,
}

fn save(path: &std::path::Path, bytes: Vec<u8>, count: usize) -> AppResult<Option<Saved>> {
    std::fs::write(path, bytes).map_err(|_| AppError::Invalid(tr!("file tidak bisa disimpan di lokasi itu", "the file cannot be saved in that location").into()))?;
    Ok(Some(Saved { file: file_name(path), count }))
}

#[tauri::command(async)]
pub fn dual_state(state: State<'_, AppState>) -> AppResult<DualState> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    state::state(&conn)
}

/// Saves the file for the second researcher. With `share` a new set is drawn first;
/// without it the current set is saved again. None when cancelled.
#[tauri::command(async)]
pub fn dual_send(app: AppHandle, state: State<'_, AppState>, share: Option<i64>) -> AppResult<Option<Saved>> {
    let Some(path) = ask_path(&app, tr!("Simpan berkas skrining untuk rekan", "Save the screening file for your colleague"), tr!("celah-skrining.json", "celah-screening.json").into(), "JSON", "json")? else { return Ok(None) };
    let (bytes, count) = {
        let mut conn = state.db.lock().map_err(|_| AppError::Internal)?;
        if let Some(share) = share {
            first::start(&mut conn, share)?;
        }
        first::task(&conn)?
    };
    save(&path, bytes, count)
}

/// Saves the second researcher's decisions. None when cancelled.
#[tauri::command(async)]
pub fn dual_return(app: AppHandle, state: State<'_, AppState>) -> AppResult<Option<Saved>> {
    let (bytes, count) = second::result(&*state.db.lock().map_err(|_| AppError::Internal)?)?;
    let Some(path) = ask_path(&app, tr!("Simpan hasil skrining", "Save the screening results"), tr!("celah-hasil-skrining.json", "celah-screening-results.json").into(), "JSON", "json")? else { return Ok(None) };
    save(&path, bytes, count)
}

/// Opens either file: documents from a colleague, or their decisions. None when cancelled.
#[tauri::command(async)]
pub fn dual_open(app: AppHandle, state: State<'_, AppState>) -> AppResult<Option<Opened>> {
    let picked = app.dialog().file().set_title(tr!("Buka berkas skrining Celah", "Open a Celah screening file")).add_filter("JSON", &["json"]).blocking_pick_file();
    let Some(picked) = picked else { return Ok(None) };
    let path = picked.into_path().map_err(|_| AppError::Invalid(tr!("lokasi file tidak didukung", "unsupported file location").into()))?;
    let f = file::parse(&import::read_text(&path)?)?;
    let mut conn = state.db.lock().map_err(|_| AppError::Internal)?;
    Ok(Some(match f.body {
        Body::Task { criteria, documents } => Opened { kind: "task", count: second::open(&mut conn, &f.head.token, &criteria, &documents)? },
        Body::Result { decisions } => Opened { kind: "result", count: first::receive(&mut conn, &f.head.token, &decisions)? },
    }))
}

#[tauri::command(async)]
pub fn dual_resolve(state: State<'_, AppState>, paper_id: i64, decision: String) -> AppResult<DualState> {
    let mut conn = state.db.lock().map_err(|_| AppError::Internal)?;
    first::resolve(&mut conn, paper_id, &decision)?;
    state::state(&conn)
}
