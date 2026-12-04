//! Bookkeeping for completing reference lists from the Scopus Abstract Retrieval API:
//! Scopus documents (from a search or a file export) with no reference list that were
//! never looked up, and storing what came back.

use super::text_refs::add_refs;
use crate::error::AppResult;
use rusqlite::{params, Connection};

const PENDING: &str = "FROM papers p WHERE p.ext_id LIKE 'scopus:2-s2.0-%'
     AND NOT EXISTS (SELECT 1 FROM paper_refs r WHERE r.paper_id = p.id)
     AND NOT EXISTS (SELECT 1 FROM scopus_refs_checked c WHERE c.paper_id = p.id)";

pub fn remaining(conn: &Connection) -> AppResult<i64> {
    Ok(conn.query_row(&format!("SELECT COUNT(*) {PENDING}"), [], |r| r.get(0))?)
}

/// Up to `limit` (paper id, EID) pairs still to look up.
pub fn pending(conn: &Connection, limit: i64) -> AppResult<Vec<(i64, String)>> {
    let mut stmt = conn.prepare(&format!("SELECT p.id, substr(p.ext_id, 8) {PENDING} ORDER BY p.id LIMIT ?1"))?;
    let rows = stmt.query_map(params![limit], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
    Ok(rows)
}

/// Stores `refs` for a document that still has none and marks it checked, also when the
/// list is empty. Returns true when references were added.
pub fn store(conn: &mut Connection, id: i64, refs: &[String]) -> AppResult<bool> {
    let tx = conn.transaction()?;
    let added = add_refs(&tx, id, refs)?;
    tx.execute("INSERT OR IGNORE INTO scopus_refs_checked (paper_id) VALUES (?1)", params![id])?;
    tx.commit()?;
    Ok(added)
}

#[cfg(test)]
mod tests {
    use crate::db::{insert::insert_many, open_memory, papers::NewPaper};

    #[test]
    fn offers_scopus_documents_once_and_never_overwrites_references() {
        let mut conn = open_memory();
        let p = |id: &str, refs: &[&str]| NewPaper { ext_id: id.into(), title: id.into(), refs: refs.iter().map(|r| r.to_string()).collect(), ..Default::default() };
        let docs = [p("scopus:2-s2.0-1", &[]), p("scopus:2-s2.0-2", &["HE K, 2016, CVPR"]), p("openalex:W1", &[]), p("scopus:2-s2.0-3", &[])];
        insert_many(&mut conn, &docs, "Test").unwrap();
        let todo = super::pending(&conn, 10).unwrap();
        assert_eq!(todo.iter().map(|t| t.1.as_str()).collect::<Vec<_>>(), vec!["2-s2.0-1", "2-s2.0-3"], "with references or not from Scopus: left out");
        let (a, b) = (todo[0].0, todo[1].0);
        assert!(super::store(&mut conn, a, &["Chen L., Title, (2019) Source".into()]).unwrap());
        assert!(!super::store(&mut conn, b, &[]).unwrap(), "an empty list still marks the document");
        assert_eq!(super::remaining(&conn).unwrap(), 0);
        assert!(!super::store(&mut conn, a, &["Other, (2020)".into()]).unwrap(), "existing references stay");
        let (n, count): (i64, i64) = conn.query_row("SELECT (SELECT COUNT(*) FROM paper_refs WHERE paper_id = ?1), ref_count FROM papers WHERE id = ?1", [a], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!((n, count), (1, 1));
    }
}
