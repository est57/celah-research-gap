//! AI audit: what the AI did in this project, a methods paragraph about it, and the blind
//! agreement check between the researcher and the AI screening suggestions.

use crate::db::agreement::{self, AgreementState};
use crate::db::ai_usage::{self, AiUsage};
use crate::error::{AppError, AppResult};
use crate::report::ai_methods;
use crate::AppState;
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
pub struct AiReport {
    pub usage: AiUsage,
    pub methods: String,
}

#[tauri::command(async)]
pub fn ai_audit(state: State<'_, AppState>) -> AppResult<AiReport> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    let usage = ai_usage::usage(&conn)?;
    let methods = ai_methods::paragraph(&usage, env!("CARGO_PKG_VERSION"));
    Ok(AiReport { usage, methods })
}

#[tauri::command(async)]
pub fn agreement_state(state: State<'_, AppState>) -> AppResult<AgreementState> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    agreement::state(&conn)
}

#[tauri::command(async)]
pub fn agreement_start(state: State<'_, AppState>, size: i64) -> AppResult<AgreementState> {
    let mut conn = state.db.lock().map_err(|_| AppError::Internal)?;
    agreement::start(&mut conn, size)?;
    agreement::state(&conn)
}

#[tauri::command(async)]
pub fn agreement_decide(state: State<'_, AppState>, paper_id: i64, decision: String) -> AppResult<AgreementState> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    agreement::decide(&conn, paper_id, &decision)?;
    agreement::state(&conn)
}
