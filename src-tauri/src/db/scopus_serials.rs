//! Journal metrics from the Scopus Serial Title API: which journals of the collection
//! still need a lookup, storing what came back, and SQL fragments that read the metrics
//! of the current `papers` row by ISSN.

use super::sjr::PAPER_ISSNS;
use crate::error::AppResult;
use crate::scopus::serial_parse::Serial;
use rusqlite::{params, Connection};
use std::collections::HashSet;

/// CiteScore quartile of the current row's journal, NULL when Scopus gave none.
pub fn quartile_sql() -> String {
    format!("(SELECT c.quartile FROM main.scopus_serials c WHERE c.issn IN ({PAPER_ISSNS}) AND c.quartile IS NOT NULL ORDER BY c.metric_year DESC, c.issn LIMIT 1)")
}

/// One stored metric of the current row's journal. `column` is one of a fixed set.
pub fn metric_sql(column: &'static str) -> String {
    assert!(matches!(column, "citescore" | "snip" | "sjr"), "unknown metric column");
    format!("(SELECT c.{column} FROM main.scopus_serials c WHERE c.issn IN ({PAPER_ISSNS}) AND c.{column} IS NOT NULL ORDER BY c.metric_year DESC, c.issn LIMIT 1)")
}

/// Journals Scopus knows, counted once per title.
pub fn found(conn: &Connection) -> AppResult<i64> {
    Ok(conn.query_row("SELECT COUNT(DISTINCT COALESCE(source_id, title)) FROM main.scopus_serials WHERE found = 1", [], |r| r.get(0))?)
}

/// The ISSN lists of journals in the collection with no ISSN looked up yet, one list per
/// journal, each ISSN eight characters.
fn waiting(conn: &Connection) -> AppResult<Vec<Vec<String>>> {
    let checked: HashSet<String> = conn.prepare("SELECT issn FROM main.scopus_serials")?.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
    let mut stmt = conn.prepare("SELECT DISTINCT issn FROM main.papers WHERE issn IS NOT NULL AND issn <> '' ORDER BY issn")?;
    let lists = stmt.query_map([], |r| r.get::<_, String>(0))?;
    let (mut out, mut seen) = (Vec::new(), HashSet::new());
    for list in lists {
        let issns: Vec<String> = list?.split("; ").filter_map(crate::scopus::serial_parse::issn).take(3).collect();
        if issns.is_empty() || issns.iter().any(|i| checked.contains(i) || seen.contains(i)) {
            continue;
        }
        seen.extend(issns.iter().cloned());
        out.push(issns);
    }
    Ok(out)
}

pub fn remaining(conn: &Connection) -> AppResult<i64> {
    Ok(waiting(conn)?.len() as i64)
}

pub fn pending(conn: &Connection, limit: usize) -> AppResult<Vec<Vec<String>>> {
    let mut all = waiting(conn)?;
    all.truncate(limit);
    Ok(all)
}

/// Stores the lookup for a journal under the ISSNs asked for and those Scopus listed;
/// `None` records that Scopus does not know them. Returns true when metrics were found.
pub fn store(conn: &mut Connection, asked: &[String], serial: Option<&Serial>) -> AppResult<bool> {
    let tx = conn.transaction()?;
    {
        const COLUMNS: &str = "(issn, found, title, source_id, citescore, citescore_year, snip, sjr, metric_year, percentile, quartile, subjects)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)";
        // The ISSNs asked for take this answer; other ISSNs Scopus listed keep an earlier one.
        let mut asked_put = tx.prepare_cached(&format!("INSERT OR REPLACE INTO scopus_serials {COLUMNS}"))?;
        let mut listed_put = tx.prepare_cached(&format!("INSERT OR IGNORE INTO scopus_serials {COLUMNS}"))?;
        let empty = Serial::default();
        let s = serial.unwrap_or(&empty);
        let listed = s.issns.iter().filter(|i| !asked.contains(i));
        for (issn, is_asked) in asked.iter().map(|i| (i, true)).chain(listed.map(|i| (i, false))) {
            let put = if is_asked { &mut asked_put } else { &mut listed_put };
            put.execute(params![
                issn, serial.is_some(), s.title, s.source_id, s.citescore, s.citescore_year,
                s.snip, s.sjr, s.metric_year, s.percentile, s.quartile, s.subjects
            ])?;
        }
    }
    tx.commit()?;
    Ok(serial.is_some())
}

#[cfg(test)]
#[path = "scopus_serials_tests.rs"]
mod tests;
