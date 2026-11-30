//! Deleting a project. Its database is first copied to the "terhapus" folder, where the
//! newest copies are kept, so a mistaken delete can still be recovered by hand.

use super::{create, path_of, save, Registry};
use crate::error::{AppError, AppResult};
use crate::export;
use rusqlite::{Connection, OpenFlags};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const TRASH: &str = "terhapus";
const KEEP: usize = 3;

/// Copies a project's database to the trash folder. `open` is its connection when the
/// project is the open one; otherwise the file is read on its own.
pub fn keep_copy(dir: &Path, id: &str, open: Option<&Connection>) -> AppResult<()> {
    let trash = dir.join(TRASH);
    std::fs::create_dir_all(&trash).map_err(|_| AppError::Internal)?;
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let target = trash.join(format!("{id}-{secs}.sqlite"));
    match open {
        Some(conn) => export::backup(conn, &target)?,
        None => {
            let source = path_of(dir, id)?;
            if source.exists() {
                let conn = Connection::open_with_flags(&source, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
                export::backup(&conn, &target)?;
            }
        }
    }
    prune(&trash);
    Ok(())
}

/// Keeps only the newest copies in the trash folder.
fn prune(trash: &Path) {
    let Ok(entries) = std::fs::read_dir(trash) else { return };
    let mut files: Vec<_> = entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "sqlite"))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    files.sort_by_key(|f| std::cmp::Reverse(f.0));
    for (_, path) in files.into_iter().skip(KEEP) {
        let _ = std::fs::remove_file(path);
    }
}

/// The project to open when the open project `id` is deleted. When it is the last one,
/// an empty project is created so there is always one to work in.
pub fn successor(dir: &Path, r: &mut Registry, id: &str) -> AppResult<String> {
    if let Some(other) = r.names.keys().find(|k| *k != id) {
        return Ok(other.clone());
    }
    create(dir, r, crate::tr!("Proyek baru", "New project"))
}

/// Removes a project that is not open: its files and its registry entry.
pub fn delete(dir: &Path, r: &mut Registry, id: &str) -> AppResult<()> {
    if id == r.current || !r.names.contains_key(id) {
        return Err(AppError::Invalid(crate::tr!("proyek yang sedang dibuka tidak bisa dihapus", "the open project cannot be deleted").into()));
    }
    let path = path_of(dir, id)?;
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
    r.names.remove(id);
    save(dir, r)
}
