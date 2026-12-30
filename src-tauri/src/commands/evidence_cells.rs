//! What a researcher does with a cell of the evidence map: check recent literature, save it
//! as a gap, rule it out, and export the table.

use super::export::{ask_path, file_name};
use super::idea::IdeaCheck;
use super::with_analysis;
use crate::analysis::current_year;
use crate::analysis::evidence_map::{self, search::CellSearch};
use crate::db::{checks, facets};
use crate::error::{AppError, AppResult};
use crate::search::SearchQuery;
use crate::secrets::{self, Service};
use crate::{export, openalex, verify, AppState};
use tauri::{AppHandle, State};

/// Recent records fetched per check, and how far back "recent" goes, as for other gaps.
const PER_CELL: u32 = 50;
const RECENT_YEARS: i32 = 2;

/// The topic as the researcher wrote it, without empty entries; `search::topic` has checked it.
fn tidy(topic: &str) -> String {
    topic.split(',').map(str::trim).filter(|f| !f.is_empty()).collect::<Vec<_>>().join(", ")
}

/// Searches recent OpenAlex records for papers that fall in both categories and are not in the
/// collection. For a cell saved as a gap the result is kept with that gap.
#[tauri::command]
pub async fn check_evidence_cell(state: State<'_, AppState>, row: i64, col: i64, topic: String) -> AppResult<IdeaCheck> {
    let opening = state.opening();
    let (cell, year) = {
        let conn = state.db_of(opening)?;
        (CellSearch::new(&conn, row, col, &topic)?, current_year(&conn)?)
    };
    let query = cell.query();
    let api_key = tauri::async_runtime::spawn_blocking(|| secrets::get(Service::Openalex)).await.map_err(|_| AppError::Internal)??;
    let search = SearchQuery { text: query.clone(), year_from: year - RECENT_YEARS, year_to: year, doc_type: None, max_results: PER_CELL };
    let found = openalex::search_abstracts(&state.http, &search, api_key.as_deref()).await?;
    let mut conn = state.db_of(opening)?;
    let papers = verify::candidates(&conn, &found, |p| cell.matches(&p.title, p.abstract_text.as_deref(), &p.countries))?;
    let saved = facets::cells(&conn)?.into_iter().find(|c| c.mark == facets::Mark::Gap && (c.a, c.b) == (row.min(col), row.max(col)));
    if let Some(saved) = saved {
        facets::set_topic(&conn, row, col, &tidy(&topic))?;
        checks::save(&mut conn, &saved.key, &query, &papers)?;
    }
    let matching = papers.iter().filter(|p| p.matches).count();
    Ok(IdeaCheck { query, found: papers.len(), matching, verdict: checks::verdict(matching as i64), papers })
}

/// Saves the cell for Gap Explorer and returns its gap key. Both categories need a document,
/// because every gap must rest on at least one.
#[tauri::command(async)]
pub fn save_evidence_gap(state: State<'_, AppState>, row: i64, col: i64, topic: String) -> AppResult<String> {
    let opening = state.opening();
    evidence_map::search::topic(&topic)?;
    with_analysis(&state, |conn| evidence_map::both_used(conn, row, col))?;
    let conn = state.db_of(opening)?;
    facets::save_gap(&conn, row, col, &tidy(&topic))
}

/// `irrelevant` true rules the cell out; false removes its mark, saved gap included.
#[tauri::command(async)]
pub fn mark_evidence_cell(state: State<'_, AppState>, row: i64, col: i64, irrelevant: bool) -> AppResult<()> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    if irrelevant { facets::mark_irrelevant(&conn, row, col) } else { facets::clear_cell(&conn, row, col) }
}

/// The table as CSV, one line per cell. Resolves to None when the dialog is cancelled.
#[tauri::command(async)]
pub fn export_evidence_map(app: AppHandle, state: State<'_, AppState>, row: i64, col: i64, within: Option<i64>) -> AppResult<Option<String>> {
    let bytes = with_analysis(&state, |conn| export::evidence::write(conn, row, col, within))?;
    let name = crate::tr!("celah-peta-bukti.csv", "celah-evidence-map.csv");
    let Some(path) = ask_path(&app, crate::tr!("Ekspor Peta bukti", "Export evidence map"), name.into(), "CSV", "csv")? else { return Ok(None) };
    std::fs::write(&path, bytes).map_err(|_| AppError::Invalid(crate::tr!("file tidak bisa disimpan di lokasi itu", "the file cannot be saved in that location").into()))?;
    Ok(Some(file_name(&path)))
}
