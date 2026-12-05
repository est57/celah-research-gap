//! Projects: one SQLite file each, so collections, reviews, synonyms and ideas of
//! different topics stay apart. The registry (names and the current project) is a
//! small JSON file next to the databases. The original database is the main project,
//! which can be deleted like any other as long as one project remains.

mod remove;
#[cfg(test)]
mod tests;

pub use remove::{delete, keep_copy, successor};

use crate::analysis::gaps::model::slug;
use crate::db;
use crate::error::{AppError, AppResult};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const MAIN: &str = "utama";
const REGISTRY: &str = "proyek.json";
const MAX_NAME: usize = 60;
const MAX_PROJECTS: usize = 50;

#[derive(Serialize, Deserialize, Clone)]
pub struct Registry {
    pub current: String,
    pub names: BTreeMap<String, String>,
}

#[derive(Serialize)]
pub struct ProjectInfo {
    pub id: String,
    pub name: String,
    pub documents: i64,
    pub current: bool,
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Database file of a project; ids are checked so they can never leave the projects folder.
pub fn path_of(dir: &Path, id: &str) -> AppResult<PathBuf> {
    if id == MAIN {
        return Ok(dir.join("celah.sqlite"));
    }
    if !valid_id(id) {
        return Err(AppError::Invalid(crate::tr!("proyek tidak dikenal", "unknown project").into()));
    }
    Ok(dir.join("proyek").join(format!("{id}.sqlite")))
}

pub fn load(dir: &Path) -> Registry {
    let main = || Registry { current: MAIN.into(), names: BTreeMap::from([(MAIN.to_string(), "Proyek utama".to_string())]) };
    let Ok(text) = std::fs::read_to_string(dir.join(REGISTRY)) else { return main() };
    match serde_json::from_str::<Registry>(&text) {
        // The main project may have been deleted; then another one opens instead.
        Ok(mut r) if !r.names.is_empty() && r.names.keys().all(|k| k == MAIN || valid_id(k)) => {
            if !r.names.contains_key(&r.current) {
                r.current = r.names.keys().next().cloned().unwrap_or_else(|| MAIN.into());
            }
            r
        }
        _ => main(),
    }
}

/// Written to a temporary file first, then moved into place.
pub fn save(dir: &Path, r: &Registry) -> AppResult<()> {
    let text = serde_json::to_string_pretty(r).map_err(|_| AppError::Internal)?;
    let tmp = dir.join("proyek.json.tmp");
    std::fs::write(&tmp, text).map_err(|_| AppError::Internal)?;
    std::fs::rename(&tmp, dir.join(REGISTRY)).map_err(|_| AppError::Internal)
}

fn clean_name(raw: &str) -> AppResult<String> {
    let name = raw.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME || name.chars().any(char::is_control) {
        return Err(AppError::Invalid(crate::tr!(format!("nama proyek harus 1 sampai {MAX_NAME} karakter"), format!("project name must be 1 to {MAX_NAME} characters"))));
    }
    Ok(name.to_string())
}

pub fn list(dir: &Path, r: &Registry) -> Vec<ProjectInfo> {
    r.names
        .iter()
        .map(|(id, name)| {
            let documents = path_of(dir, id)
                .ok()
                .and_then(|p| db::crypt::open_ro(&p).ok())
                .and_then(|c| c.query_row("SELECT COUNT(*) FROM papers", [], |row| row.get(0)).ok())
                .unwrap_or(0);
            // The default name of the main project follows the interface language.
            let name = if id == MAIN && name == "Proyek utama" { crate::tr!("Proyek utama", "Main project").to_string() } else { name.clone() };
            ProjectInfo { id: id.clone(), name, documents, current: *id == r.current }
        })
        .collect()
}

/// Creates the project's database (with every migration) and returns its id.
pub fn create(dir: &Path, r: &mut Registry, raw_name: &str) -> AppResult<String> {
    create_from(dir, r, raw_name, None)
}

/// As `create`, starting from a copy of the Celah database at `from` when given
/// (a project exported on another computer); the copy is then migrated.
pub fn create_from(dir: &Path, r: &mut Registry, raw_name: &str, from: Option<&Path>) -> AppResult<String> {
    let name = clean_name(raw_name)?;
    if r.names.len() >= MAX_PROJECTS {
        return Err(AppError::Invalid(crate::tr!(format!("paling banyak {MAX_PROJECTS} proyek"), format!("at most {MAX_PROJECTS} projects"))));
    }
    let base: String = { let s = slug(&name); if valid_id(&s) && s != MAIN { s.chars().take(36).collect() } else { "proyek".into() } };
    let id = (1..).map(|n| if n == 1 { base.clone() } else { format!("{base}-{n}") }).find(|id| !r.names.contains_key(id)).unwrap_or(base);
    let path = path_of(dir, &id)?;
    std::fs::create_dir_all(dir.join("proyek")).map_err(|_| AppError::Internal)?;
    if let Some(source) = from {
        let src = db::crypt::open_ro(source)?;
        crate::export::backup(&src, &path)?;
        // A plain file from another computer is copied plain; encrypt it here.
        if let Some(key) = db::crypt::key() {
            db::crypt::encrypt_file(&path, key).inspect_err(|_| {
                let _ = std::fs::remove_file(&path);
            })?;
        }
    }
    if let Err(e) = db::open(&path) {
        let _ = std::fs::remove_file(&path);
        return Err(e);
    }
    r.names.insert(id.clone(), name);
    save(dir, r)?;
    Ok(id)
}

pub fn rename(dir: &Path, r: &mut Registry, id: &str, raw_name: &str) -> AppResult<()> {
    let name = clean_name(raw_name)?;
    let slot = r.names.get_mut(id).ok_or_else(|| AppError::Invalid(crate::tr!("proyek tidak dikenal", "unknown project").into()))?;
    *slot = name;
    save(dir, r)
}
