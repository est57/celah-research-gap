use super::enrich::EnrichReport;
use crate::db::meta_fill;
use crate::error::{AppError, AppResult};
use crate::openalex::lookup::{self, MAX_DOIS};
use crate::secrets::{self, Service};
use crate::{http, AppState};
use tauri::State;

/// Documents looked up per run, 20 requests of 50 DOIs.
const PER_RUN: i64 = 1000;

#[tauri::command(async)]
pub fn metadata_pending(state: State<'_, AppState>) -> AppResult<i64> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    meta_fill::remaining(&conn)
}

/// Completes missing keywords and abstracts from OpenAlex by DOI, in batches, holding
/// the database lock only while reading the list and saving each batch.
#[tauri::command]
pub async fn complete_metadata(state: State<'_, AppState>) -> AppResult<EnrichReport> {
    let opening = state.opening();
    let todo = {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        meta_fill::pending(&conn, PER_RUN)?
    };
    let api_key = tauri::async_runtime::spawn_blocking(|| secrets::get(Service::Openalex))
        .await
        .map_err(|_| AppError::Internal)??;
    let all: Vec<(String, i64)> = todo.into_iter().collect();
    let (mut checked, mut gained, mut error) = (0, 0, None);
    for (i, chunk) in all.chunks(MAX_DOIS).enumerate() {
        if i > 0 {
            http::pause(200).await;
        }
        let dois: Vec<String> = chunk.iter().map(|(d, _)| d.clone()).collect();
        let found = match lookup::by_doi(&state.http, &dois, api_key.as_deref()).await {
            Ok(f) => f,
            Err(e) => {
                error = Some(e.to_string());
                break;
            }
        };
        let mut conn = state.db_of(opening)?;
        gained += meta_fill::save(&mut conn, &chunk.iter().cloned().collect(), &found)?;
        checked += dois.len();
    }
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    Ok(EnrichReport { checked, gained, remaining: meta_fill::remaining(&conn)?, error })
}
