//! Evidence map: axes and categories, the crossed table, and the documents behind it.

use super::with_analysis;
use crate::analysis::evidence_map::{self, templates, DocPage, Map, Pick};
use crate::db::facets::{self, Axis, Value};
use crate::error::{AppError, AppResult};
use crate::AppState;
use serde::Serialize;
use tauri::State;

const MAX_PAGE: usize = 100_000;

#[derive(Serialize)]
pub struct Setup {
    axes: Vec<Axis>,
    templates: Vec<templates::Info>,
    /// Offered as the topic of literature checks.
    topic: String,
}

#[tauri::command(async)]
pub fn evidence_setup(state: State<'_, AppState>) -> AppResult<Setup> {
    with_analysis(&state, |conn| Ok(Setup { axes: facets::axes(conn)?, templates: templates::list(), topic: evidence_map::search::suggested_topic(conn)? }))
}

/// Adds the axes of a built-in template; `template` must be one of its ids.
#[tauri::command(async)]
pub fn apply_evidence_template(state: State<'_, AppState>, template: String) -> AppResult<usize> {
    let opening = state.opening();
    let countries = with_analysis(&state, templates::countries)?;
    let mut conn = state.db_of(opening)?;
    templates::apply(&mut conn, &countries, &template)
}

/// Names, terms and counts are validated in `facets::save_axis`.
#[tauri::command(async)]
pub fn save_evidence_axis(state: State<'_, AppState>, id: Option<i64>, name: String, kind: String, values: Vec<Value>) -> AppResult<i64> {
    let mut conn = state.db.lock().map_err(|_| AppError::Internal)?;
    facets::save_axis(&mut conn, id, &name, &kind, &values)
}

#[tauri::command(async)]
pub fn delete_evidence_axis(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    facets::delete_axis(&conn, id)
}

#[tauri::command(async)]
pub fn evidence_map(state: State<'_, AppState>, row: i64, col: i64, within: Option<i64>) -> AppResult<Map> {
    with_analysis(&state, |conn| evidence_map::compute(conn, row, col, within))
}

#[tauri::command(async)]
pub fn evidence_documents(state: State<'_, AppState>, row: i64, col: i64, within: Option<i64>, pick: Pick, page: usize) -> AppResult<DocPage> {
    if page > MAX_PAGE {
        return facets::invalid(crate::tr!("parameter halaman tidak sah", "invalid page parameter"));
    }
    with_analysis(&state, |conn| evidence_map::documents(conn, row, col, within, pick, page))
}

/// The researcher's categories for a document; `values` None returns it to the draft and an
/// empty list records that the document does not state it.
#[tauri::command(async)]
pub fn set_evidence_entry(state: State<'_, AppState>, paper_id: i64, axis_id: i64, values: Option<Vec<i64>>) -> AppResult<()> {
    let mut conn = state.db.lock().map_err(|_| AppError::Internal)?;
    match values {
        Some(values) => facets::set_entry(&mut conn, paper_id, axis_id, &values),
        None => facets::clear_entry(&mut conn, paper_id, axis_id),
    }
}
