use super::text_refs::TextRefsReport;
use crate::db::scopus_serials;
use crate::error::{AppError, AppResult};
use crate::scopus::refs::Creds;
use crate::scopus::serial::Lookup;
use crate::secrets::{self, Service};
use crate::{http, AppState};
use tauri::State;

/// Journals looked up per run, one request each against the key's weekly quota.
const PER_RUN: usize = 200;
/// Elsevier allows the Serial Title API six requests per second.
const PAUSE_MS: u64 = 200;

/// Fetches CiteScore, SJR, SNIP and subject areas from Scopus for journals of the
/// collection not looked up yet, holding the database lock only while reading the list
/// and saving each journal. A refused or failed request stops the run; journals before
/// it are saved. `gained` counts journals Scopus knows.
#[tauri::command]
pub async fn complete_scopus_journals(state: State<'_, AppState>) -> AppResult<TextRefsReport> {
    let opening = state.opening();
    let (key, token) = tauri::async_runtime::spawn_blocking(|| Ok::<_, AppError>((secrets::get(Service::Scopus)?, secrets::get(Service::ScopusToken)?)))
        .await
        .map_err(|_| AppError::Internal)??;
    let key = key.ok_or_else(|| AppError::Invalid(crate::tr!("isi kunci API Scopus di Pengaturan > Sumber data", "enter a Scopus API key in Settings > Data sources").into()))?;
    let creds = Creds::new(&key, token.as_deref())?;
    let todo = {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        scopus_serials::pending(&conn, PER_RUN)?
    };
    let mut lookup = Lookup::default();
    let (mut checked, mut gained, mut error) = (0, 0, None);
    for (i, issns) in todo.iter().enumerate() {
        if i > 0 {
            http::pause(PAUSE_MS).await;
        }
        // Scopus may know a journal only by its print or only by its electronic ISSN.
        let mut serial = None;
        for (j, issn) in issns.iter().enumerate() {
            if j > 0 {
                http::pause(PAUSE_MS).await;
            }
            match lookup.fetch(&state.http, issn, &creds).await {
                Ok(Some(s)) => {
                    serial = Some(s);
                    break;
                }
                Ok(None) => {}
                Err(e) => {
                    error = Some(e.to_string());
                    break;
                }
            }
        }
        if error.is_some() {
            break;
        }
        let mut conn = state.db_of(opening)?;
        gained += usize::from(scopus_serials::store(&mut conn, issns, serial.as_ref())?);
        checked += 1;
    }
    let remaining = {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        scopus_serials::remaining(&conn)?
    };
    Ok(TextRefsReport { checked, gained, remaining, error })
}
