use super::text_refs::TextRefsReport;
use crate::db::scopus_refs;
use crate::error::{AppError, AppResult};
use crate::scopus::refs::{self, Creds};
use crate::secrets::{self, Service};
use crate::{http, AppState};
use tauri::State;

/// Documents looked up per run. Each takes one request or more, and Elsevier counts them
/// against the weekly quota of the key, so a run stays small.
const PER_RUN: i64 = 100;
/// Pause between documents, below the per-second limit Elsevier sets for API keys.
const PAUSE_MS: u64 = 150;

#[tauri::command(async)]
pub fn scopus_references_pending(state: State<'_, AppState>) -> AppResult<i64> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    scopus_refs::remaining(&conn)
}

/// Fills in reference lists from Scopus for Scopus documents without one, holding the
/// database lock only while reading the list and saving each document. A refused or
/// failed request stops the run; documents before it are saved.
#[tauri::command]
pub async fn complete_scopus_references(state: State<'_, AppState>) -> AppResult<TextRefsReport> {
    let opening = state.opening();
    let (key, token) = tauri::async_runtime::spawn_blocking(|| Ok::<_, AppError>((secrets::get(Service::Scopus)?, secrets::get(Service::ScopusToken)?)))
        .await
        .map_err(|_| AppError::Internal)??;
    let key = key.ok_or_else(|| AppError::Invalid(crate::tr!("isi kunci API Scopus di Pengaturan > Sumber data", "enter a Scopus API key in Settings > Data sources").into()))?;
    let creds = Creds::new(&key, token.as_deref())?;
    let todo = {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        scopus_refs::pending(&conn, PER_RUN)?
    };
    let (mut checked, mut gained, mut error) = (0, 0, None);
    for (i, (id, eid)) in todo.iter().enumerate() {
        if i > 0 {
            http::pause(PAUSE_MS).await;
        }
        let list = match refs::fetch(&state.http, eid, &creds).await {
            Ok(l) => l,
            Err(e) => {
                error = Some(e.to_string());
                break;
            }
        };
        let mut conn = state.db_of(opening)?;
        gained += usize::from(scopus_refs::store(&mut conn, *id, &list)?);
        checked += 1;
    }
    let remaining = {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        scopus_refs::remaining(&conn)?
    };
    Ok(TextRefsReport { checked, gained, remaining, error })
}
