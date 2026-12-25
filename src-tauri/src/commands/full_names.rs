//! Full author names from OpenAlex for documents whose authors are stored as initials.

use crate::db::full_names;
use crate::error::{AppError, AppResult};
use crate::openalex::lookup::{by_doi, MAX_DOIS};
use crate::openalex::refs::filter_safe_doi;
use crate::secrets::{self, Service};
use crate::{http, AppState};
use serde::Serialize;
use std::collections::HashMap;
use tauri::State;

/// Documents looked up per run: 10 requests of 50 DOIs.
const PER_RUN: usize = 500;
const PAUSE_MS: u64 = 200;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NamesReport {
    pub checked: usize,
    /// Author names replaced with full names.
    pub updated: usize,
    pub remaining: usize,
    /// Set when a request failed; batches before it are saved.
    pub error: Option<String>,
}

#[tauri::command(async)]
pub fn author_names_pending(state: State<'_, AppState>) -> AppResult<usize> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    Ok(full_names::pending(&conn, 0)?.1)
}

#[tauri::command]
pub async fn complete_author_names(state: State<'_, AppState>) -> AppResult<NamesReport> {
    let opening = state.opening();
    let key = tauri::async_runtime::spawn_blocking(|| secrets::get(Service::Openalex)).await.map_err(|_| AppError::Internal)??;
    let todo: Vec<(i64, String)> = {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        full_names::pending(&conn, PER_RUN)?.0
    };
    let (mut checked, mut updated, mut error) = (0, 0, None);
    for (i, batch) in todo.chunks(MAX_DOIS).enumerate() {
        if i > 0 {
            http::pause(PAUSE_MS).await;
        }
        let dois: Vec<String> = batch.iter().map(|(_, d)| d.clone()).filter(|d| filter_safe_doi(d)).collect();
        let found = if dois.is_empty() { Vec::new() } else {
            match by_doi(&state.http, &dois, key.as_deref()).await {
                Ok(f) => f,
                Err(e) => {
                    error = Some(e.to_string());
                    break;
                }
            }
        };
        let names: HashMap<String, Vec<String>> = found.into_iter().filter_map(|p| Some((p.doi?, p.author_names))).collect();
        let conn = state.db_of(opening)?;
        for (id, doi) in batch {
            if let Some(list) = names.get(doi) {
                updated += full_names::upgrade(&conn, *id, list)?;
            }
            full_names::mark_checked(&conn, *id)?;
            checked += 1;
        }
    }
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    let remaining = full_names::pending(&conn, 0)?.1;
    Ok(NamesReport { checked, updated, remaining, error })
}
