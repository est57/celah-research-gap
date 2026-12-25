//! Restoring the collection from a backup file. The file is checked first (integrity,
//! expected tables, schema version), then its pages are copied into the live database
//! with SQLite's backup API, so the app does not need to restart.

use crate::db;
use crate::error::{AppError, AppResult};
use rusqlite::Connection;
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub documents: i64,
    pub reviews: i64,
    /// Schema version of the backup; older ones are migrated after restoring.
    pub schema: i64,
}

fn invalid(msg: &str) -> AppError {
    AppError::Invalid(msg.into())
}

/// SQLite would read a write-ahead log lying beside the file as part of it. Celah's own
/// backups never have one, and a crafted one is an attack (CVE-2026-119375).
fn has_wal(path: &Path) -> bool {
    let mut wal = path.as_os_str().to_owned();
    wal.push("-wal");
    std::fs::metadata(wal).is_ok_and(|m| m.len() > 0)
}

/// Opens `path` read-only and checks it is an intact Celah database this version can use.
pub fn inspect(path: &Path) -> AppResult<BackupInfo> {
    if has_wal(path) {
        return Err(invalid(crate::tr!(
            "di samping file ini ada file -wal, jadi ini bukan cadangan yang utuh. Pakai file dari Cadangkan atau Ekspor proyek",
            "there is a -wal file next to this one, so it is not a complete backup. Use a file made with Back up or Export project"
        )));
    }
    let conn = db::crypt::open_ro(path)
        .map_err(|_| invalid(crate::tr!("file tidak bisa dibuka sebagai database", "the file cannot be opened as a database")))?;
    let check: String = conn
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .map_err(|_| invalid(crate::tr!("file ini bukan database SQLite", "this file is not a SQLite database")))?;
    if check != "ok" {
        return Err(invalid(crate::tr!("file cadangan rusak (pemeriksaan integritas gagal)", "the backup file is damaged (integrity check failed)")));
    }
    let schema: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if schema > db::SCHEMA_VERSION {
        return Err(invalid(crate::tr!("cadangan ini dibuat oleh versi Celah yang lebih baru; perbarui aplikasi dulu", "this backup was made by a newer version of Celah; update the app first")));
    }
    let has = |table: &str| -> AppResult<bool> {
        Ok(conn.prepare("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1")?.exists([table])?)
    };
    if schema < 2 || !has("papers")? {
        return Err(invalid(crate::tr!("file ini bukan cadangan Celah", "this file is not a Celah backup")));
    }
    let documents = conn.query_row("SELECT COUNT(*) FROM papers", [], |r| r.get(0))?;
    let reviews = if has("gap_reviews")? { conn.query_row("SELECT COUNT(*) FROM gap_reviews", [], |r| r.get(0))? } else { 0 };
    Ok(BackupInfo { documents, reviews, schema })
}

/// Replaces the live database with `from`, then brings it to the current schema.
/// Callers save a backup of the current data first.
pub fn restore(conn: &mut Connection, from: &Path) -> AppResult<()> {
    inspect(from)?;
    // Pages cannot be copied between plain and encrypted files, so tables are re-created.
    let key = if db::crypt::is_plain(from) { None } else { db::crypt::key() };
    db::crypt::import_into(conn, from, key)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    db::migrate(conn)
}
