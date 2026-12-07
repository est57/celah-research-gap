//! Exports the documents of chosen authors, countries or documents as CSV, BibTeX or RIS.
//! Author and country exports use the analysis connection so they follow the active
//! filter like the tables do; documents ticked in the collection are exported as they are.

use super::export::{ask_path, file_name, Saved};
use super::with_analysis;
use crate::error::{AppError, AppResult};
use crate::{export, tr, AppState};
use rusqlite::{params_from_iter, Connection};
use tauri::{AppHandle, State};

const MAX_KEYS: usize = 5000;

/// Checks the request: a known kind and format, 1 to 500 short printable keys,
/// and two-letter codes for countries.
fn checked<'a>(kind: &str, format: &str, keys: &'a [String]) -> AppResult<(&'static str, &'a [String])> {
    let column = match kind {
        "authors" => "SELECT DISTINCT paper_id FROM paper_authors WHERE name_key IN",
        "countries" => "SELECT DISTINCT paper_id FROM paper_countries WHERE code IN",
        // The supporting documents of a gap, by paper id.
        "papers" | "selection" => "SELECT id FROM papers WHERE id IN",
        _ => return Err(AppError::Invalid(tr!("jenis ekspor tidak dikenal", "unknown export kind").into())),
    };
    if !matches!(format, "csv" | "bibtex" | "ris") {
        return Err(AppError::Invalid(tr!("format ekspor tidak dikenal", "unknown export format").into()));
    }
    let bad = |k: &String| k.is_empty() || k.chars().count() > 200 || k.chars().any(char::is_control)
        || (kind == "countries" && !(k.len() == 2 && k.bytes().all(|b| b.is_ascii_uppercase())))
        || (matches!(kind, "papers" | "selection") && !(k.len() <= 18 && k.bytes().all(|b| b.is_ascii_digit())));
    if keys.is_empty() || keys.len() > MAX_KEYS || keys.iter().any(bad) {
        return Err(AppError::Invalid(tr!("pilih 1 sampai 5.000 baris yang valid", "choose 1 to 5,000 valid rows").into()));
    }
    Ok((column, keys))
}

/// Ids of the documents linked to `keys`, oldest first. The SQL prefix is a fixed literal;
/// the keys are bound parameters.
fn ids(conn: &Connection, select: &str, keys: &[String]) -> AppResult<Vec<i64>> {
    let marks = vec!["?"; keys.len()].join(", ");
    let sql = format!("SELECT id FROM papers WHERE id IN ({select} ({marks})) ORDER BY year IS NULL, year, id");
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params_from_iter(keys), |r| r.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// `kind` is "authors" (name keys), "countries" (ISO codes), "papers" (gap evidence ids) or
/// "selection" (ids ticked in the collection, outside any filter); `format` is "csv",
/// "bibtex" or "ris".
#[tauri::command(async)]
pub fn export_documents_of(app: AppHandle, state: State<'_, AppState>, kind: String, format: String, keys: Vec<String>) -> AppResult<Option<Saved>> {
    let (select, keys) = checked(&kind, &format, &keys)?;
    let (bytes, ext, count) = if kind == "selection" {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        export::build_ids(&conn, &ids(&conn, select, keys)?, &format)?
    } else {
        with_analysis(&state, |conn| export::build_ids(conn, &ids(conn, select, keys)?, &format))?
    };
    if count == 0 {
        return Err(AppError::Invalid(tr!("tidak ada dokumen untuk baris yang dipilih", "no documents for the chosen rows").into()));
    }
    let stem = match (kind.as_str(), crate::lang::english()) {
        ("authors", false) => "celah-dokumen-penulis",
        ("authors", true) => "celah-author-documents",
        ("papers", false) => "celah-bukti-celah",
        ("papers", true) => "celah-gap-evidence",
        ("selection", false) => "celah-dokumen-terpilih",
        ("selection", true) => "celah-selected-documents",
        (_, false) => "celah-dokumen-negara",
        (_, true) => "celah-country-documents",
    };
    let label = match ext { "bib" => "BibTeX", "csv" => "CSV", _ => "RIS" };
    let Some(path) = ask_path(&app, tr!("Ekspor dokumen", "Export documents"), format!("{stem}.{ext}"), label, ext)? else { return Ok(None) };
    std::fs::write(&path, bytes).map_err(|_| AppError::Invalid(tr!("file tidak bisa disimpan di lokasi itu", "the file cannot be saved in that location").into()))?;
    Ok(Some(Saved { file: file_name(&path), count }))
}

/// Saves a structure network (same parameters as the screen) as GraphML or Pajek .net.
#[tauri::command(async)]
pub fn export_network(app: AppHandle, state: State<'_, AppState>, params: crate::analysis::structure::StructureParams, format: String) -> AppResult<Option<Saved>> {
    let built = with_analysis(&state, |conn| crate::analysis::structure::compute(conn, &params))?;
    let (text, ext) = export::network::write(&built.network, &format)?;
    if built.network.nodes.is_empty() {
        return Err(AppError::Invalid(tr!("jaringan ini masih kosong", "this network is empty").into()));
    }
    let stem = format!("celah-{}", params.unit.replace('_', "-"));
    let label = if ext == "graphml" { "GraphML" } else { "Pajek" };
    let Some(path) = ask_path(&app, tr!("Ekspor jaringan", "Export network"), format!("{stem}.{ext}"), label, ext)? else { return Ok(None) };
    std::fs::write(&path, text).map_err(|_| AppError::Invalid(tr!("file tidak bisa disimpan di lokasi itu", "the file cannot be saved in that location").into()))?;
    Ok(Some(Saved { file: file_name(&path), count: built.network.nodes.len() }))
}

#[cfg(test)]
mod tests {
    use super::{checked, ids};
    use crate::db::insert::insert_many;
    use crate::db::{open_memory, papers::NewPaper};

    #[test]
    fn finds_documents_by_author_or_country_and_rejects_bad_input() {
        let mut conn = open_memory();
        let paper = |id: &str, author: &str, country: &str, year| NewPaper {
            ext_id: id.into(), title: format!("Paper {id}"), year: Some(year), author_names: vec![author.into()], countries: vec![country.into()], ..Default::default()
        };
        insert_many(&mut conn, &[paper("a", "Chen, L", "CN", 2022), paper("b", "Rahman, M", "BD", 2020), paper("c", "Chen, L", "US", 2019)], "Scopus").unwrap();
        let keys = vec!["chen l".to_string()];
        let (sel, k) = checked("authors", "ris", &keys).unwrap();
        assert_eq!(ids(&conn, sel, k).unwrap().len(), 2);
        let codes = vec!["BD".to_string(), "US".to_string()];
        let (sel, k) = checked("countries", "bibtex", &codes).unwrap();
        assert_eq!(ids(&conn, sel, k).unwrap().len(), 2);
        assert!(checked("countries", "ris", &["bd".to_string()]).is_err());
        assert!(checked("journals", "ris", &keys).is_err());
        assert!(checked("authors", "pdf", &keys).is_err());
        assert!(checked("authors", "ris", &[]).is_err());
        let first: i64 = conn.query_row("SELECT MIN(id) FROM papers", [], |r| r.get(0)).unwrap();
        let one = vec![first.to_string()];
        let (sel, k) = checked("papers", "ris", &one).unwrap();
        assert_eq!(ids(&conn, sel, k).unwrap(), vec![first]);
        assert!(checked("papers", "ris", &["1 OR 1=1".to_string()]).is_err());
    }
}
