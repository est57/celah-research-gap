//! How an uploaded own theme sits in the (filtered) collection: how often its terms occur,
//! how recent that work is, and which of the collection's main keywords it rarely meets,
//! the places where a gap between the researcher's theme and the field may be.

use super::journals::matcher::has_word;
use crate::db::own_themes::{OwnTheme, Term};
use crate::error::AppResult;
use rusqlite::Connection;
use serde::Serialize;
use std::collections::HashMap;

const MAIN_KEYWORDS: usize = 12;
const LINKS: usize = 5;
const RECENT_YEARS: i32 = 3;

#[derive(Serialize, Debug)]
pub struct TermUse {
    pub term: String,
    pub own: usize,
    /// Collection documents containing the term.
    pub collection: usize,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Link {
    pub keyword: String,
    /// Collection documents with the keyword.
    pub docs: usize,
    /// Of those, documents that also contain the theme's terms.
    pub together: usize,
    pub expected: f64,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ThemeFit {
    pub id: i64,
    pub name: String,
    pub documents: i64,
    pub terms: Vec<TermUse>,
    /// Collection documents containing any of the terms.
    pub collection_docs: usize,
    pub collection_total: usize,
    /// Share of those from the last three years of the collection.
    pub recent_share: f64,
    /// Main keywords of the collection the theme meets least, weakest first.
    pub links: Vec<Link>,
}

pub fn fit(conn: &Connection, themes: Vec<OwnTheme>) -> AppResult<Vec<ThemeFit>> {
    let mut stmt = conn.prepare(
        "SELECT year, lower(COALESCE(title, '') || ' | ' || COALESCE(abstract, '') || ' | ' || COALESCE(keywords, '') || ' | ' || COALESCE(keywords_plus, '')),
                lower(COALESCE(keywords, '') || ';' || COALESCE(keywords_plus, '')) FROM papers",
    )?;
    let docs: Vec<(Option<i32>, String, Vec<String>)> = stmt
        .query_map([], |r| {
            let kws: String = r.get(2)?;
            Ok((r.get(0)?, r.get(1)?, kws.split(';').map(|k| k.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|k| k.len() > 2).collect()))
        })?
        .collect::<Result<_, _>>()?;
    let recent_from = docs.iter().filter_map(|d| d.0).max().map(|y| y - (RECENT_YEARS - 1));
    let mut kw_docs: HashMap<&str, usize> = HashMap::new();
    for d in &docs {
        for k in &d.2 {
            *kw_docs.entry(k.as_str()).or_default() += 1;
        }
    }
    let mut main: Vec<(&str, usize)> = kw_docs.into_iter().collect();
    main.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    Ok(themes.into_iter().map(|t| one(&docs, &main, recent_from, t)).collect())
}

fn one(docs: &[(Option<i32>, String, Vec<String>)], main: &[(&str, usize)], recent_from: Option<i32>, t: OwnTheme) -> ThemeFit {
    let has = |text: &str, term: &Term| has_word(text, &term.term);
    let terms: Vec<TermUse> = t.terms.iter().map(|x| TermUse { term: x.term.clone(), own: x.n, collection: docs.iter().filter(|d| has(&d.1, x)).count() }).collect();
    let hit: Vec<bool> = docs.iter().map(|d| t.terms.iter().any(|x| has(&d.1, x))).collect();
    let in_theme = hit.iter().filter(|h| **h).count();
    let recent = docs.iter().zip(&hit).filter(|(d, h)| **h && matches!((d.0, recent_from), (Some(y), Some(f)) if y >= f)).count();
    let total = docs.len();
    let mut links: Vec<Link> = main
        .iter()
        .filter(|(k, _)| !t.terms.iter().any(|x| x.term == *k || has_word(k, &x.term)))
        .take(MAIN_KEYWORDS)
        .map(|&(k, n)| {
            let together = docs.iter().zip(&hit).filter(|(d, h)| **h && d.2.iter().any(|x| x == k)).count();
            Link { keyword: k.to_string(), docs: n, together, expected: if total > 0 { (in_theme * n) as f64 / total as f64 } else { 0.0 } }
        })
        .collect();
    // Weakest first: together far below what independent topics would give.
    links.sort_by(|a, b| (a.together as f64 / a.expected.max(0.5)).total_cmp(&(b.together as f64 / b.expected.max(0.5))).then(b.docs.cmp(&a.docs)));
    links.truncate(LINKS);
    ThemeFit {
        id: t.id,
        name: t.name,
        documents: t.documents,
        terms,
        collection_docs: in_theme,
        collection_total: total,
        recent_share: if in_theme > 0 { recent as f64 / in_theme as f64 } else { 0.0 },
        links,
    }
}

#[cfg(test)]
#[path = "own_theme_tests.rs"]
mod tests;
