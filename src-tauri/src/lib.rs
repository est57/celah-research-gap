mod agent;
mod analysis;
mod arxiv;
mod commands;
mod crossref;
mod db;
mod error;
mod europepmc;
mod export;
mod geo;
mod http;
mod import;
mod lang;
#[cfg(test)]
mod live_authors;
#[cfg(test)]
mod live_check;
#[cfg(test)]
mod live_coupling;
#[cfg(test)]
mod live_duplicates;
#[cfg(test)]
mod live_evolution;
#[cfg(test)]
mod live_hist;
#[cfg(test)]
mod live_idea;
#[cfg(test)]
mod live_rpys;
#[cfg(test)]
mod live_scale;
#[cfg(test)]
mod live_words;
#[cfg(test)]
mod live_e2e;
#[cfg(test)]
mod live_ai;
#[cfg(test)]
mod live_agent;
#[cfg(test)]
mod live_validation;
#[cfg(test)]
mod live_corpus;
mod openai;
mod openalex;
mod projects;
mod report;
mod pubmed;
mod scopus;
mod search;
mod secrets;
mod startup;
mod semantic_scholar;
mod text;
mod unpaywall;
mod validate;
mod verify;
mod watch_auto;

use std::sync::Mutex;

pub struct AppState {
    /// Read-write connection to the whole collection: imports, reviews, merges, settings.
    pub db: Mutex<rusqlite::Connection>,
    /// Read-only connection that sees only the filtered collection; used by every analysis.
    pub analysis: Mutex<db::analysis_conn::AnalysisDb>,
    /// Location of the open project's database, so a restore never reads from it.
    pub db_path: Mutex<std::path::PathBuf>,
    /// App data folder holding the projects and their registry.
    pub data_dir: std::path::PathBuf,
    /// Backup chosen in the first restore step, waiting for the user's confirmation.
    pub pending_restore: Mutex<Option<std::path::PathBuf>>,
    pub http: reqwest::Client,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Used only from Rust (commands::import); no dialog permission is granted to the frontend.
        .plugin(tauri_plugin_dialog::init())
        // Also used only from Rust (commands::update), so no updater permission is granted either.
        .plugin(tauri_plugin_updater::Builder::new().build())
        // Opens document links from Rust (commands::oa) only; no opener permission is granted.
        .plugin(tauri_plugin_opener::init())
        // Notifications are raised from Rust (watch_auto) only; no permission is granted to the frontend.
        .plugin(tauri_plugin_notification::init())
        .setup(startup::setup)
        .invoke_handler(commands::handler())
        .run(tauri::generate_context!())
        .expect("failed to start Celah");
}
