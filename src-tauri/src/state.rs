//! What every command shares, and the guard that keeps slow work in its own project.

use crate::db::analysis_conn::AnalysisDb;
use crate::error::{AppError, AppResult};
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

pub struct AppState {
    /// Read-write connection to the whole collection: imports, reviews, merges, settings.
    pub db: Mutex<Connection>,
    /// Read-only connection that sees only the filtered collection; used by every analysis.
    pub analysis: Mutex<AnalysisDb>,
    /// Location of the open project's database, so a restore never reads from it.
    pub db_path: Mutex<PathBuf>,
    /// App data folder holding the projects and their registry.
    pub data_dir: PathBuf,
    /// Backup chosen in the first restore step, waiting for the user's confirmation.
    pub pending_restore: Mutex<Option<PathBuf>>,
    pub http: reqwest::Client,
    /// Raised whenever the data behind `db` is replaced; see `opening`.
    pub openings: AtomicU64,
}

/// One opening of a project. Document ids mean something only within it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opening(u64);

pub fn other_project() -> AppError {
    AppError::Invalid(crate::tr!(
        "proyek lain dibuka atau cadangan dipulihkan selama proses berjalan; hasil yang tersisa tidak disimpan",
        "another project was opened or a backup restored meanwhile; the remaining results were not saved"
    ).into())
}

impl AppState {
    /// Take this before reading what a request is about, and save with `db_of`.
    pub fn opening(&self) -> Opening {
        Opening(self.openings.load(Ordering::SeqCst))
    }

    /// The database, only while it still holds the project of `opening`. Use it after every
    /// wait on the network: ids of one project name other documents in the next.
    pub fn db_of(&self, opening: Opening) -> AppResult<MutexGuard<'_, Connection>> {
        let conn = self.db.lock().map_err(|_| AppError::Internal)?;
        if self.opening() == opening { Ok(conn) } else { Err(other_project()) }
    }

    /// Call with the database lock held, when its data is about to be replaced.
    pub fn reopened(&self) {
        self.openings.fetch_add(1, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_of_a_closed_project_cannot_save() {
        let dir = std::env::temp_dir().join(format!("celah-state-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.sqlite");
        let db = Mutex::new(crate::db::open(&path).unwrap());
        let state = AppState {
            db, analysis: Mutex::new(AnalysisDb::open(&path).unwrap()), db_path: Mutex::new(path), data_dir: dir.clone(),
            pending_restore: Mutex::new(None), http: reqwest::Client::new(), openings: AtomicU64::new(0),
        };
        let before = state.opening();
        assert!(state.db_of(before).is_ok());
        state.reopened();
        assert!(matches!(state.db_of(before), Err(AppError::Invalid(_))));
        assert!(state.db_of(state.opening()).is_ok());
        drop(state);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
