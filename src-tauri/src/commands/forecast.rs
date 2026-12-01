use super::with_analysis;
use crate::analysis::forecast::{self, Forecast};
use crate::error::AppResult;
use crate::AppState;
use tauri::State;

/// Keyword trends projected two years ahead, on the documents the analyses use.
#[tauri::command(async)]
pub fn topic_forecast(state: State<'_, AppState>) -> AppResult<Forecast> {
    with_analysis(&state, forecast::from_conn)
}
