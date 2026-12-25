//! Start-up of the app state. A failure here is shown to the user in a native dialog
//! before the app closes, instead of the app quitting without a word.

use crate::{commands, db, http, projects, watch_auto, AppState};
use std::sync::{atomic::AtomicU64, Mutex};
use tauri::Manager;

type Res = Result<(), Box<dyn std::error::Error>>;

/// Opens the data folder and the last project, then registers the app state.
fn start(app: &mut tauri::App) -> Res {
    let dir = app.path().app_data_dir()?;
    std::fs::create_dir_all(&dir)?;
    // Owner-only permissions and encrypted databases, before any database opens.
    db::crypt_init::init(&dir)?;
    crate::ai::load(&dir);
    // The project open last time; a missing file falls back to the main project.
    let registry = projects::load(&dir);
    let path = projects::path_of(&dir, &registry.current)
        .ok()
        .filter(|p| p.exists())
        .unwrap_or_else(|| dir.join("celah.sqlite"));
    // The main connection runs the migrations before the analysis connection opens.
    let conn = db::open(&path)?;
    let analysis = db::analysis_conn::AnalysisDb::open(&path)?;
    let http = http::client()?;
    app.manage(commands::agent::AgentStore::default());
    app.manage(AppState {
        db: Mutex::new(conn),
        analysis: Mutex::new(analysis),
        db_path: Mutex::new(path),
        data_dir: dir,
        pending_restore: Mutex::new(None),
        http,
        openings: AtomicU64::new(0),
    });
    watch_auto::start(app.handle().clone());
    Ok(())
}

/// The error text without the "invalid input" prefix, which reads wrong at start-up.
fn message(e: &(dyn std::error::Error + 'static)) -> String {
    match e.downcast_ref::<crate::error::AppError>() {
        Some(crate::error::AppError::Invalid(m)) => m.clone(),
        _ => e.to_string(),
    }
}

/// The setup hook. It runs on the main thread, so the synchronous dialog is safe here.
pub fn setup(app: &mut tauri::App) -> Res {
    if let Err(e) = start(app) {
        eprintln!("[startup] {e}");
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(crate::tr!("Celah tidak dapat dibuka", "Celah cannot be opened"))
            .set_description(message(e.as_ref()))
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
        std::process::exit(1);
    }
    Ok(())
}
