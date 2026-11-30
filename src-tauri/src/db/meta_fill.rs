//! Bookkeeping for completing missing keywords and abstracts from OpenAlex by DOI.
//! Records from Crossref and Semantic Scholar have no keywords and often no abstract,
//! which leaves the keyword analyses empty. Only empty fields are ever filled.

use super::fill::fill;
use super::papers::NewPaper;
use crate::error::AppResult;
use crate::openalex::refs::filter_safe_doi;
use rusqlite::{params, Connection};
use std::collections::HashMap;

// OpenAlex records already carry what OpenAlex knows, so they are never looked up again.
const PENDING: &str = "FROM papers p WHERE NOT EXISTS (SELECT 1 FROM meta_checked m WHERE m.paper_id = p.id)
     AND p.ext_id NOT LIKE 'openalex:%' AND p.doi IS NOT NULL
     AND ((COALESCE(p.keywords, '') = '' AND COALESCE(p.keywords_plus, '') = '') OR COALESCE(p.abstract, '') = '')";

pub fn remaining(conn: &Connection) -> AppResult<i64> {
    Ok(conn.query_row(&format!("SELECT COUNT(*) {PENDING}"), [], |r| r.get(0))?)
}

/// DOI -> paper id for up to `limit` documents still missing keywords or an abstract.
/// Documents whose DOI cannot be used in a filter are marked checked right away.
pub fn pending(conn: &Connection, limit: i64) -> AppResult<HashMap<String, i64>> {
    let mut stmt = conn.prepare(&format!("SELECT p.id, p.doi {PENDING} ORDER BY p.id LIMIT ?1"))?;
    let rows: Vec<(i64, String)> = stmt.query_map(params![limit], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
    let mut out = HashMap::new();
    let mut unusable = Vec::new();
    for (id, doi) in rows {
        if filter_safe_doi(&doi) { out.insert(doi, id); } else { unusable.push(id); }
    }
    mark_checked(conn, &unusable)?;
    Ok(out)
}

fn mark_checked(conn: &Connection, ids: &[i64]) -> AppResult<()> {
    let mut stmt = conn.prepare_cached("INSERT OR IGNORE INTO meta_checked (paper_id) VALUES (?1)")?;
    for id in ids {
        stmt.execute(params![id])?;
    }
    Ok(())
}

/// Fills the requested documents from the records found and marks them all checked.
/// Returns how many documents gained keywords or an abstract.
pub fn save(conn: &mut Connection, requested: &HashMap<String, i64>, found: &[NewPaper]) -> AppResult<usize> {
    let tx = conn.transaction()?;
    let mut gained = 0;
    for p in found {
        let Some(&id) = p.doi.as_ref().and_then(|d| requested.get(d)) else { continue };
        let before = has_meta(&tx, id)?;
        fill(&tx, id, p)?;
        if has_meta(&tx, id)? > before {
            gained += 1;
        }
    }
    mark_checked(&tx, &requested.values().copied().collect::<Vec<_>>())?;
    tx.commit()?;
    Ok(gained)
}

/// Number of filled fields among keywords (either kind) and abstract.
fn has_meta(conn: &Connection, id: i64) -> AppResult<i64> {
    Ok(conn.query_row(
        "SELECT (COALESCE(keywords, '') <> '' OR COALESCE(keywords_plus, '') <> '') + (COALESCE(abstract, '') <> '') FROM papers WHERE id = ?1",
        params![id],
        |r| r.get(0),
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{insert::insert_many, open_memory};

    fn crossref(id: &str, doi: &str) -> NewPaper {
        NewPaper { ext_id: id.into(), doi: Some(doi.into()), title: format!("Cough sound {id}"), year: Some(2024), ..Default::default() }
    }

    #[test]
    fn fills_missing_keywords_once_without_overwriting() {
        let mut conn = open_memory();
        let mut kept = crossref("crossref:b", "10.1/b");
        kept.abstract_text = Some("own abstract".into());
        insert_many(&mut conn, &[crossref("crossref:a", "10.1/a"), kept, crossref("crossref:c", "10.1/a|x")], "Crossref").unwrap();
        assert_eq!(remaining(&conn).unwrap(), 3);
        let todo = pending(&conn, 10).unwrap();
        assert_eq!(todo.len(), 2, "the unsafe DOI is skipped and marked");
        let mut found = crossref("openalex:W1", "10.1/b");
        found.keywords = Some("cough; audio".into());
        found.abstract_text = Some("OpenAlex abstract".into());
        assert_eq!(save(&mut conn, &todo, &[found]).unwrap(), 1);
        let (kw, abs): (String, String) = conn.query_row("SELECT keywords, abstract FROM papers WHERE doi = '10.1/b'", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!((kw.as_str(), abs.as_str()), ("cough; audio", "own abstract"));
        assert_eq!(remaining(&conn).unwrap(), 0, "documents not found are not asked again");
    }

    /// Hits the real OpenAlex API: `cargo test --lib meta_fill -- --ignored`.
    #[tokio::test]
    #[ignore]
    async fn completes_a_real_crossref_record_from_openalex() {
        let mut conn = open_memory();
        insert_many(&mut conn, &[crossref("crossref:r", "10.1148/radiol.2017162326")], "Crossref").unwrap();
        let todo = pending(&conn, 10).unwrap();
        let dois: Vec<String> = todo.keys().cloned().collect();
        let found = crate::openalex::lookup::by_doi(&crate::http::client().unwrap(), &dois, None).await.unwrap();
        assert_eq!(save(&mut conn, &todo, &found).unwrap(), 1);
        let kw: String = conn.query_row("SELECT keywords FROM papers", [], |r| r.get(0)).unwrap();
        assert!(!kw.is_empty());
    }
}
