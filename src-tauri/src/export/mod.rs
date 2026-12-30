//! Exporting the collection (CSV, BibTeX, RIS) and backing up the database file.

pub mod csv_out;
pub mod evidence;
pub mod replication;
mod replication_tables;
#[cfg(test)]
mod replication_tests;
pub mod image;
pub mod network;
pub mod restore;
#[cfg(test)]
mod tests;

use crate::error::{AppError, AppResult};
use crate::report::bibtex;
use crate::report::cite::{self, Work};
use rusqlite::{params, Connection};
use std::path::Path;

/// Ids per lookup, well under SQLite's bound-parameter limit.
const CHUNK: usize = 900;

/// Works for every document `conn` can see, oldest first.
fn works(conn: &Connection) -> AppResult<Vec<Work>> {
    let mut stmt = conn.prepare("SELECT id FROM papers ORDER BY year IS NULL, year, id")?;
    let ids: Vec<i64> = stmt.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
    works_of(conn, &ids)
}

/// Works for the given ids, in that order; unknown ids are skipped.
fn works_of(conn: &Connection, ids: &[i64]) -> AppResult<Vec<Work>> {
    let mut out = Vec::with_capacity(ids.len());
    for chunk in ids.chunks(CHUNK) {
        let mut found = cite::load(conn, chunk)?;
        out.extend(chunk.iter().filter_map(|id| found.remove(id)));
    }
    Ok(out)
}

/// The export in `format` ("csv", "bibtex" or "ris"), its file extension and the document count.
pub fn build(conn: &Connection, format: &str) -> AppResult<(Vec<u8>, &'static str, usize)> {
    Ok(match format {
        "csv" => {
            let (bytes, n) = csv_out::write(conn)?;
            (bytes, "csv", n)
        }
        "bibtex" | "ris" => {
            let list = works(conn)?;
            let text = if format == "bibtex" { bibtex::bibtex(&list) } else { bibtex::ris(&list) };
            (text.into_bytes(), if format == "bibtex" { "bib" } else { "ris" }, list.len())
        }
        _ => return Err(AppError::Invalid(crate::tr!("format ekspor tidak dikenal", "unknown export format").into())),
    })
}

/// CSV, BibTeX or RIS for the given documents only, with the file extension and the count.
pub fn build_ids(conn: &Connection, ids: &[i64], format: &str) -> AppResult<(Vec<u8>, &'static str, usize)> {
    if format == "csv" {
        let (bytes, n) = csv_out::write_ids(conn, ids)?;
        return Ok((bytes, "csv", n));
    }
    let list = works_of(conn, ids)?;
    match format {
        "bibtex" => Ok((bibtex::bibtex(&list).into_bytes(), "bib", list.len())),
        "ris" => Ok((bibtex::ris(&list).into_bytes(), "ris", list.len())),
        _ => Err(AppError::Invalid(crate::tr!("format ekspor tidak dikenal", "unknown export format").into())),
    }
}

/// A consistent copy of the whole database at `target` (VACUUM INTO), written next to it
/// first and then moved into place, so a failed backup never leaves a half-written file.
/// The copy keeps the encryption of `conn`: use it for copies inside the data folder.
pub fn backup(conn: &Connection, target: &Path) -> AppResult<()> {
    let tmp = target.with_extension("celah-tmp");
    let _ = std::fs::remove_file(&tmp);
    let tmp_text = tmp.to_str().ok_or_else(|| AppError::Invalid(crate::tr!("lokasi file tidak didukung", "unsupported file location").into()))?;
    conn.execute("VACUUM main INTO ?1", params![tmp_text])?;
    place(&tmp, target)
}

/// As `backup`, but always a plain SQLite file, so it opens on another computer.
pub fn backup_portable(conn: &Connection, target: &Path) -> AppResult<()> {
    let tmp = target.with_extension("celah-tmp");
    let _ = std::fs::remove_file(&tmp);
    if let Err(e) = crate::db::crypt::export(conn, &tmp, None) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    place(&tmp, target)
}

fn place(tmp: &Path, target: &Path) -> AppResult<()> {
    std::fs::rename(tmp, target).map_err(|_| {
        let _ = std::fs::remove_file(tmp);
        AppError::Invalid(crate::tr!("cadangan tidak bisa disimpan di lokasi itu", "the backup cannot be saved in that location").into())
    })
}
