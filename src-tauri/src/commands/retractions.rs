//! Retracted documents in the collection, checked in Crossref (with Retraction Watch data).

use crate::crossref::{refs::BATCH, retractions::{askable, by_doi}};
use crate::db::retractions::{self, RetractionStatus};
use crate::error::{AppError, AppResult};
use crate::{tr, AppState};
use serde::Serialize;
use std::collections::HashMap;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

/// Documents per run, 20 requests of 20 DOIs.
const PER_RUN: i64 = 400;

#[derive(Serialize)]
pub struct RetractionRun {
    pub checked: usize,
    pub remaining: i64,
    /// Set when a request failed; answers before it are saved.
    pub error: Option<String>,
}

#[tauri::command(async)]
pub fn retraction_status(state: State<'_, AppState>) -> AppResult<RetractionStatus> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    retractions::status(&conn)
}

/// Checks documents never looked up or due again; `again` makes every document due first.
/// The database lock is held only to read the list and to save each batch.
#[tauri::command]
pub async fn check_retractions(state: State<'_, AppState>, again: bool) -> AppResult<RetractionRun> {
    let opening = state.opening();
    let skipped;
    let todo = {
        let mut conn = state.db.lock().map_err(|_| AppError::Internal)?;
        if again {
            retractions::expire(&conn)?;
        }
        let (ask, malformed): (Vec<_>, Vec<_>) = retractions::pending(&conn, PER_RUN)?.into_iter().partition(|d| askable(&d.1));
        // Stored as unknown to Crossref, so they do not come up again in every run.
        retractions::save(&mut conn, &malformed, &HashMap::new())?;
        skipped = malformed.len();
        ask
    };
    let (mut checked, mut error) = (skipped, None);
    for chunk in todo.chunks(BATCH) {
        let dois: Vec<String> = chunk.iter().map(|c| c.1.clone()).collect();
        let found: HashMap<_, _> = match by_doi(&state.http, &dois).await {
            Ok(f) => f.into_iter().collect(),
            Err(e) => {
                error = Some(e.to_string());
                break;
            }
        };
        let mut conn = state.db_of(opening)?;
        retractions::save(&mut conn, chunk, &found)?;
        checked += chunk.len();
    }
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    Ok(RetractionRun { checked, remaining: retractions::remaining(&conn)?, error })
}

/// Opens the notice in the default browser. The window sends only the document id; the
/// address is built here from the stored DOI.
#[tauri::command(async)]
pub fn open_retraction_notice(app: AppHandle, state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let doi = {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        retractions::notice(&conn, id)?
    };
    let url = doi.and_then(|d| crate::unpaywall::web_url(&format!("https://doi.org/{d}")))
        .ok_or_else(|| AppError::Invalid(tr!("pemberitahuan ini tidak punya tautan", "this notice has no link").into()))?;
    app.opener().open_url(url, None::<&str>).map_err(|_| AppError::Invalid(tr!("browser tidak bisa dibuka", "the browser could not be opened").into()))
}
