//! Start-up protection of the data folder: owner-only permissions, the database key from
//! the OS keychain (created on first run), and a one-time encryption of plain databases.

use super::crypt::{self, encrypt_file, is_encrypted, is_plain, valid};
use crate::error::{AppError, AppResult};
use crate::secrets;
use std::path::{Path, PathBuf};

/// Subfolders of the data folder that hold databases.
const FOLDERS: [&str; 3] = ["proyek", "terhapus", "cadangan-otomatis"];

/// Every database file Celah keeps in its data folder.
fn databases(dir: &Path) -> Vec<PathBuf> {
    std::iter::once(dir.to_path_buf())
        .chain(FOLDERS.iter().map(|f| dir.join(f)))
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flat_map(|entries| entries.flatten().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "sqlite"))
        .collect()
}

/// Only the user may open the data folder; its files are readable by the owner alone.
#[cfg(unix)]
fn restrict(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let set = |p: &Path, mode: u32| {
        let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode));
    };
    set(dir, 0o700);
    let entries = std::iter::once(dir.to_path_buf()).chain(FOLDERS.iter().map(|f| dir.join(f)));
    for folder in entries.filter(|d| d.is_dir()) {
        set(&folder, 0o700);
        for e in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            if e.path().is_file() {
                set(&e.path(), 0o600);
            }
        }
    }
}

/// Windows already limits a user's AppData folder to that user.
#[cfg(not(unix))]
fn restrict(_dir: &Path) {}

/// A new random key, stored and read back from the keychain; None when that fails.
fn create_key() -> Option<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).ok()?;
    let key: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    secrets::set_db_key(&key).ok()?;
    (secrets::db_key().ok()?.as_deref() == Some(key.as_str())).then_some(key)
}

fn lost_key() -> AppError {
    AppError::Invalid(crate::tr!(
        "Kunci database tidak ditemukan di keychain, sehingga data terenkripsi tidak bisa dibuka. Pulihkan dari file cadangan atau ekspor proyek.",
        "The database key is missing from the keychain, so the encrypted data cannot be opened. Restore from a backup or a project export."
    ).into())
}

/// Runs once at start-up, before any database is opened.
pub fn init(dir: &Path) -> AppResult<()> {
    restrict(dir);
    let files = databases(dir);
    let any_encrypted = files.iter().any(|f| is_encrypted(f));
    let key = match secrets::db_key() {
        Ok(Some(k)) if valid(&k) => Some(k),
        _ if any_encrypted => return Err(lost_key()),
        // No usable key yet, or no keychain at all: the data stays plain rather than locked.
        Ok(_) => create_key(),
        Err(_) => None,
    };
    if let Some(k) = &key {
        for f in files.iter().filter(|f| is_plain(f)) {
            if let Err(e) = encrypt_file(f, k) {
                eprintln!("[crypt] {} stays plain: {e}", f.display());
            }
        }
        restrict(dir);
    }
    crypt::set_key(key);
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn data_folder_and_its_databases_are_owner_only() {
        let dir = std::env::temp_dir().join(format!("celah-perm-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("proyek")).unwrap();
        std::fs::write(dir.join("celah.sqlite"), b"").unwrap();
        std::fs::write(dir.join("proyek").join("a.sqlite"), b"").unwrap();
        super::restrict(&dir);
        let mode = |p: std::path::PathBuf| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(dir.clone()), mode(dir.join("proyek"))), (0o700, 0o700));
        assert_eq!((mode(dir.join("celah.sqlite")), mode(dir.join("proyek").join("a.sqlite"))), (0o600, 0o600));
        assert_eq!(super::databases(&dir).len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
