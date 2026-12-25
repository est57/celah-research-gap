use crate::db::{insert, papers::NewPaper, search_log};
use crate::error::{AppError, AppResult};
use crate::search::{SearchQuery, Source};
use crate::state::Opening;
use crate::{arxiv, crossref, europepmc, openalex, pubmed, scopus, secrets, semantic_scholar, validate, AppState};
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SearchInput {
    query: String,
    year_from: i32,
    year_to: i32,
    doc_type: Option<String>,
    max_results: u32,
    sources: Vec<Source>,
}

/// One result per source; a failing source does not stop the others.
#[derive(Serialize)]
pub struct SourceReport {
    source: &'static str,
    fetched: usize,
    inserted: usize,
    duplicates: usize,
    error: Option<String>,
}

/// Order in which results are stored: the record kept for a document comes from the
/// richest source, and later copies only fill its empty fields.
const RICHNESS: [Source; 7] = [Source::Scopus, Source::Openalex, Source::Pubmed, Source::EuropePmc, Source::SemanticScholar, Source::Crossref, Source::Arxiv];

/// Searches every chosen source at the same time, then stores the results one source at
/// a time from the richest, so duplicates across sources merge into one document.
#[tauri::command]
pub async fn search_sources(state: State<'_, AppState>, input: SearchInput) -> AppResult<Vec<SourceReport>> {
    let opening = state.opening();
    let mut sources = validate::sources(&input.sources)?;
    let (year_from, year_to) = validate::year_range(input.year_from, input.year_to)?;
    let query = SearchQuery {
        text: validate::query(&input.query)?,
        year_from,
        year_to,
        doc_type: validate::doc_type(input.doc_type.as_deref())?,
        max_results: validate::max_results(input.max_results)?,
    };
    sources.sort_by_key(|s| RICHNESS.iter().position(|r| r == s));
    let chosen = sources.clone();
    let mut running = Vec::with_capacity(sources.len());
    for source in sources {
        let (key, token) = keys(source).await?;
        let (client, q) = (state.http.clone(), query.clone());
        running.push((source, tauri::async_runtime::spawn(async move { fetch(&client, source, &q, key.as_deref(), token.as_deref()).await })));
    }
    let mut reports = Vec::with_capacity(running.len());
    for (source, task) in running {
        let result = match task.await {
            Ok(Ok(items)) => store(state.inner(), opening, source, &items).map(|(inserted, duplicates, _)| (items.len(), inserted, duplicates)),
            Ok(Err(e)) => Err(e),
            Err(_) => Err(AppError::Internal),
        };
        reports.push(match result {
            Ok((fetched, inserted, duplicates)) => SourceReport { source: source.label(), fetched, inserted, duplicates, error: None },
            Err(err) => SourceReport { source: source.label(), fetched: 0, inserted: 0, duplicates: 0, error: Some(err.to_string()) },
        });
    }
    log(state.inner(), opening, &query, &chosen, serde_json::to_string(&reports).unwrap_or_default());
    Ok(reports)
}

/// Records the search for replication; a failure here never fails the search itself.
pub fn log(state: &AppState, opening: Opening, q: &SearchQuery, sources: &[Source], results: String) {
    let entry = search_log::LoggedSearch {
        query: q.text.clone(), sources: sources.iter().map(|s| s.label()).collect::<Vec<_>>().join(", "),
        year_from: q.year_from, year_to: q.year_to, doc_type: q.doc_type.map(str::to_string), max_results: q.max_results, results, at: String::new(),
    };
    if let Ok(conn) = state.db_of(opening) {
        let _ = search_log::record(&conn, &entry);
    }
}

/// API key and, for Scopus, the institution token. Keychain access can block on an OS
/// prompt, so it runs off the async workers.
async fn keys(source: Source) -> AppResult<(Option<String>, Option<String>)> {
    let key = match source.key_service() {
        Some(service) => tauri::async_runtime::spawn_blocking(move || secrets::get(service)).await.map_err(|_| AppError::Internal)??,
        None => None,
    };
    let token = match source {
        Source::Scopus => tauri::async_runtime::spawn_blocking(|| secrets::get(secrets::Service::ScopusToken)).await.map_err(|_| AppError::Internal)??,
        _ => None,
    };
    Ok((key, token))
}

async fn fetch(client: &reqwest::Client, source: Source, q: &SearchQuery, key: Option<&str>, token: Option<&str>) -> AppResult<Vec<NewPaper>> {
    Ok(match source {
        Source::Openalex => openalex::search(client, q, key).await?,
        Source::SemanticScholar => semantic_scholar::search(client, q, key).await?,
        Source::Crossref => crossref::search(client, q).await?,
        Source::Pubmed => pubmed::search(client, q, key).await?,
        Source::EuropePmc => europepmc::search(client, q).await?,
        Source::Arxiv => arxiv::search(client, q).await?,
        Source::Scopus => scopus::search(client, q, key, token).await?,
    })
}

/// Saves fetched records. Returns (inserted, duplicates, ids of the new documents).
fn store(state: &AppState, opening: Opening, source: Source, items: &[NewPaper]) -> AppResult<(usize, usize, Vec<i64>)> {
    let mut conn = state.db_of(opening)?;
    // Ids only grow and the lock is held, so the new documents are those above the old maximum.
    let before: i64 = conn.query_row("SELECT COALESCE(MAX(id), 0) FROM papers", [], |r| r.get(0))?;
    let (inserted, duplicates) = insert::insert_many(&mut conn, items, source.label())?;
    let mut stmt = conn.prepare("SELECT id FROM papers WHERE id > ?1 ORDER BY id")?;
    let ids = stmt.query_map([before], |r| r.get(0))?.collect::<Result<Vec<i64>, _>>()?;
    Ok((inserted, duplicates, ids))
}

/// Searches one source and saves the results. Returns (fetched, inserted, duplicates, ids of the new documents).
pub async fn run_source(state: &AppState, opening: Opening, source: Source, q: &SearchQuery) -> AppResult<(usize, usize, usize, Vec<i64>)> {
    let (key, token) = keys(source).await?;
    let items = fetch(&state.http, source, q, key.as_deref(), token.as_deref()).await?;
    let (inserted, duplicates, ids) = store(state, opening, source, &items)?;
    Ok((items.len(), inserted, duplicates, ids))
}
