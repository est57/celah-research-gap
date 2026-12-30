//! The documents behind a cell, or those not yet read on both axes.

use super::classify::read;
use crate::error::AppResult;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

const PAGE: usize = 25;

/// Which documents to list.
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase", tag = "kind")]
pub enum Pick {
    /// Those in one row category and one column category.
    Cell { row: i64, col: i64 },
    /// Those with at least one axis unknown.
    Unread,
    /// Those AI answered on at least one axis, for the researcher to check.
    Ai,
}

#[derive(Serialize, Debug)]
pub struct DocPlace {
    pub values: Vec<i64>,
    /// Terms the categories were found by.
    pub terms: Vec<String>,
    /// Sentences of the text an AI answer rests on.
    pub quotes: Vec<String>,
    /// "user", "ai", "text", "author" or "" (unknown).
    pub origin: &'static str,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Doc {
    pub paper_id: i64,
    pub title: String,
    pub year: Option<i32>,
    pub authors: String,
    pub source: Option<String>,
    pub abstract_text: Option<String>,
    /// On the row axis, then on the column axis.
    pub places: Vec<DocPlace>,
}

#[derive(Serialize, Debug)]
pub struct DocPage {
    pub total: usize,
    pub size: usize,
    pub docs: Vec<Doc>,
}

/// One page of documents, most cited first.
pub fn documents(conn: &Connection, row: i64, col: i64, within: Option<i64>, pick: Pick, page: usize) -> AppResult<DocPage> {
    let (.., mut list) = read(conn, row, col, within)?;
    let wanted = |p: &super::Placed| match pick {
        Pick::Cell { row, col } => p.axes[0].has(Some(row)) && p.axes[1].has(Some(col)),
        Pick::Unread => p.axes.iter().any(|a| !a.read()),
        Pick::Ai => p.axes.iter().any(|a| a.origin == "ai"),
    };
    list.retain(wanted);
    let mut cited = conn.prepare("SELECT cited_by FROM papers WHERE id = ?1")?;
    let mut keyed = Vec::with_capacity(list.len());
    for p in list.drain(..) {
        keyed.push((-cited.query_row(params![p.paper], |r| r.get::<_, i64>(0))?, p));
    }
    keyed.sort_by_key(|(k, p)| (*k, p.paper));
    let total = keyed.len();
    let mut stmt = conn.prepare("SELECT title, year, authors, source_name, NULLIF(abstract, '') FROM papers WHERE id = ?1")?;
    let docs = keyed.into_iter().skip(page.saturating_mul(PAGE)).take(PAGE).map(|(_, p)| {
        let places = p.axes.into_iter().map(|a| {
            let terms = a.values.iter().filter_map(|v| v.1.clone()).collect();
            DocPlace { values: a.values.iter().map(|v| v.0).collect(), terms, quotes: a.quotes, origin: a.origin }
        }).collect();
        Ok(stmt.query_row(params![p.paper], |r| {
            Ok(Doc { paper_id: p.paper, title: r.get(0)?, year: r.get(1)?, authors: r.get(2)?, source: r.get(3)?, abstract_text: r.get(4)?, places })
        })?)
    }).collect::<AppResult<_>>()?;
    Ok(DocPage { total, size: PAGE, docs })
}
