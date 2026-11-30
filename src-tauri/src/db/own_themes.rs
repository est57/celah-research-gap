//! Themes built from literature the researcher uploads (their own papers, a target
//! journal's issue), stored as weighted terms only; the documents stay out of the collection.

use crate::db::papers::NewPaper;
use crate::error::{AppError, AppResult};
use crate::tr;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const MAX_THEMES: i64 = 20;
const TERMS: usize = 8;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Term {
    pub term: String,
    /// Uploaded documents that carry the term.
    pub n: usize,
}

#[derive(Serialize, Debug)]
pub struct OwnTheme {
    pub id: i64,
    pub name: String,
    pub terms: Vec<Term>,
    pub documents: i64,
}

/// The most common keywords of the uploaded records; title word pairs when they have none.
pub fn top_terms(papers: &[NewPaper]) -> Vec<Term> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for p in papers {
        let mut seen: Vec<String> = Vec::new();
        for k in [&p.keywords, &p.keywords_plus].into_iter().flatten().flat_map(|k| k.split(';')) {
            let k = k.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
            if (3..=60).contains(&k.chars().count()) && !seen.contains(&k) {
                seen.push(k);
            }
        }
        if seen.is_empty() {
            let words: Vec<String> = p.title.to_lowercase().split(|c: char| !c.is_alphanumeric() && c != '-').filter(|w| w.len() > 2 && !crate::analysis::words::stop::is_stop(w)).map(String::from).collect();
            for pair in words.windows(2).map(|w| w.join(" ")) {
                if !seen.contains(&pair) {
                    seen.push(pair);
                }
            }
        }
        for k in seen {
            *counts.entry(k).or_default() += 1;
        }
    }
    let mut out: Vec<Term> = counts.into_iter().map(|(term, n)| Term { term, n }).collect();
    out.sort_by(|a, b| b.n.cmp(&a.n).then(a.term.cmp(&b.term)));
    out.truncate(TERMS);
    out
}

pub fn save(conn: &Connection, name: &str, terms: &[Term], documents: usize) -> AppResult<i64> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM own_themes", [], |r| r.get(0))?;
    if count >= MAX_THEMES {
        return Err(AppError::Invalid(tr!("maksimal 20 tema mandiri; hapus yang tidak dipakai", "at most 20 own themes; delete ones you no longer use").into()));
    }
    if terms.is_empty() {
        return Err(AppError::Invalid(tr!("file ini tidak memuat kata kunci atau judul yang bisa dipakai", "this file has no usable keywords or titles").into()));
    }
    let json = serde_json::to_string(terms).map_err(|_| AppError::Internal)?;
    conn.execute("INSERT INTO own_themes (name, terms, documents) VALUES (?1, ?2, ?3)", params![name, json, documents as i64])?;
    Ok(conn.last_insert_rowid())
}

pub fn list(conn: &Connection) -> AppResult<Vec<OwnTheme>> {
    let mut stmt = conn.prepare("SELECT id, name, terms, documents FROM main.own_themes ORDER BY id DESC")?;
    let rows = stmt.query_map([], |r| {
        let terms: String = r.get(2)?;
        Ok(OwnTheme { id: r.get(0)?, name: r.get(1)?, terms: serde_json::from_str(&terms).unwrap_or_default(), documents: r.get(3)? })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn delete(conn: &Connection, id: i64) -> AppResult<bool> {
    Ok(conn.execute("DELETE FROM own_themes WHERE id = ?1", params![id])? > 0)
}
