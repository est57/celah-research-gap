//! SQLCipher encryption of the database files. Every database Celah keeps in its data folder
//! is encrypted with one random key from the OS keychain (see `crypt_init`). Plain SQLite
//! files are still read, so backups and projects exported from older versions or other
//! computers keep working; exports meant for another computer are written plain.

use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection, OpenFlags};
use std::io::Read;
use std::path::Path;
use std::sync::OnceLock;

/// 32 random bytes as 64 hex characters, or None when the keychain is unavailable.
static KEY: OnceLock<Option<String>> = OnceLock::new();

/// The key of this computer's databases, once `crypt_init::init` has run.
pub fn key() -> Option<&'static str> {
    KEY.get().and_then(|k| k.as_deref())
}

pub(super) fn set_key(key: Option<String>) {
    let _ = KEY.set(key);
}

pub fn valid(key: &str) -> bool {
    key.len() == 64 && key.chars().all(|c| c.is_ascii_hexdigit())
}

/// SQLCipher's raw key form, which skips key derivation. `key` is hex we generated.
fn literal(key: Option<&str>) -> AppResult<String> {
    match key {
        Some(k) if valid(k) => Ok(format!("x'{k}'")),
        Some(_) => Err(AppError::Internal),
        None => Ok(String::new()),
    }
}

/// True when `path` starts with the plain SQLite header.
pub fn is_plain(path: &Path) -> bool {
    let mut head = [0u8; 16];
    std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_ok() && &head == b"SQLite format 3\0"
}

/// True when `path` holds data that is not plain SQLite, so it needs a key.
pub fn is_encrypted(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.len() > 0) && !is_plain(path)
}

/// Opens `path`, keyed with `key` unless it is a plain SQLite file.
pub fn open_with(path: &Path, flags: OpenFlags, key: Option<&str>) -> AppResult<Connection> {
    let conn = Connection::open_with_flags(path, flags)?;
    if let Some(k) = key.filter(|_| !is_plain(path)) {
        conn.pragma_update(None, "key", literal(Some(k))?)?;
    }
    Ok(conn)
}

pub fn open_rw(path: &Path) -> AppResult<Connection> {
    open_with(path, OpenFlags::default(), key())
}

pub fn open_ro(path: &Path) -> AppResult<Connection> {
    open_with(path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX, key())
}

fn path_text(path: &Path) -> AppResult<&str> {
    path.to_str().ok_or_else(|| AppError::Invalid(crate::tr!("lokasi file tidak didukung", "unsupported file location").into()))
}

/// Writes every table of `conn` to the new file `target`, encrypted with `key` or plain.
/// `conn` must be able to write (attached files share its open flags).
pub fn export(conn: &Connection, target: &Path, key: Option<&str>) -> AppResult<()> {
    conn.execute("ATTACH DATABASE ?1 AS celah_out KEY ?2", params![path_text(target)?, literal(key)?])?;
    let result = (|| -> AppResult<()> {
        conn.query_row("SELECT sqlcipher_export('celah_out')", [], |_| Ok(()))?;
        let version: i64 = conn.query_row("PRAGMA main.user_version", [], |r| r.get(0))?;
        conn.execute_batch(&format!("PRAGMA celah_out.user_version = {version}"))?;
        Ok(())
    })();
    conn.execute_batch("DETACH DATABASE celah_out")?;
    result
}

/// Replaces every table of `conn` with those of `from` (encrypted with `key`, or plain).
pub fn import_into(conn: &Connection, from: &Path, key: Option<&str>) -> AppResult<()> {
    conn.execute_batch("PRAGMA foreign_keys = OFF")?;
    conn.execute("ATTACH DATABASE ?1 AS celah_in KEY ?2", params![path_text(from)?, literal(key)?])?;
    let result = (|| -> AppResult<()> {
        let tx = conn.unchecked_transaction()?;
        let objects: Vec<(String, String)> = tx
            .prepare("SELECT type, name FROM main.sqlite_master WHERE type IN ('view', 'table') AND name NOT LIKE 'sqlite_%' ORDER BY type = 'table'")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_, _>>()?;
        for (kind, name) in objects {
            // Names come from the database itself; identifiers cannot be bound.
            let kind = if kind == "view" { "VIEW" } else { "TABLE" };
            tx.execute_batch(&format!("DROP {kind} IF EXISTS main.\"{}\"", name.replace('"', "\"\"")))?;
        }
        tx.query_row("SELECT sqlcipher_export('main', 'celah_in')", [], |_| Ok(()))?;
        let version: i64 = tx.query_row("PRAGMA celah_in.user_version", [], |r| r.get(0))?;
        tx.execute_batch(&format!("PRAGMA main.user_version = {version}"))?;
        tx.commit()?;
        Ok(())
    })();
    conn.execute_batch("DETACH DATABASE celah_in")?;
    result
}

/// Encrypts the plain database at `path` in place: a keyed copy is written and checked
/// next to it, then moved over the original.
pub fn encrypt_file(path: &Path, key: &str) -> AppResult<()> {
    if !is_plain(path) {
        return Ok(());
    }
    let tmp = path.with_extension("celah-enc");
    let _ = std::fs::remove_file(&tmp);
    let done = (|| -> AppResult<()> {
        let conn = Connection::open(path)?;
        conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
        export(&conn, &tmp, Some(key))?;
        drop(conn);
        let check: String = open_with(&tmp, OpenFlags::SQLITE_OPEN_READ_ONLY, Some(key))?.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
        if check != "ok" {
            return Err(AppError::Db);
        }
        std::fs::rename(&tmp, path).map_err(|_| AppError::Internal)
    })();
    if done.is_err() {
        let _ = std::fs::remove_file(&tmp);
        return done;
    }
    for ext in ["sqlite-wal", "sqlite-shm"] {
        let _ = std::fs::remove_file(path.with_extension(ext));
    }
    Ok(())
}

#[cfg(test)]
#[path = "crypt_tests.rs"]
mod tests;
