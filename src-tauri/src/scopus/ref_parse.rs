//! Abstract Retrieval REF view (application/json) turned into reference texts in the
//! Scopus export style ("Chen L., Wang X., Title, (2019) Source, 32 (3), pp. 1-10"), so
//! co-citation keys match references from Scopus CSV imports.

use crate::import::limits::MAX_REF_LEN;
use crate::text::clean;
use super::json::{many, text};
use serde_json::Value;

/// Authors written out per reference; longer lists end after these.
const MAX_AUTHORS: usize = 20;

pub struct RefPage {
    /// "@total-references": how many references the document has in all.
    pub total: Option<usize>,
    /// (position in the reference list, text), in response order.
    pub items: Vec<(usize, String)>,
    /// Highest position in the response, counting references that give no text.
    pub last: Option<usize>,
}

/// `offset` numbers references that carry no "@id" of their own: the count of references
/// returned on earlier pages.
pub fn parse(json: &Value, offset: usize) -> RefPage {
    let refs = &json["abstracts-retrieval-response"]["references"];
    let total = text(&refs["@total-references"]).and_then(|t| t.parse().ok());
    let all: Vec<(usize, Option<String>)> = many(&refs["reference"])
        .into_iter()
        .enumerate()
        .map(|(i, r)| (text(&r["@id"]).and_then(|p| p.parse().ok()).unwrap_or(offset + i + 1), format_ref(r)))
        .collect();
    let last = all.iter().map(|a| a.0).max();
    let items = all.into_iter().filter_map(|(pos, t)| Some((pos, t?))).collect();
    RefPage { total, items, last }
}

fn author(a: &Value) -> Option<String> {
    text(&a["ce:indexed-name"]).or_else(|| {
        let surname = text(&a["ce:surname"])?;
        Some(match text(&a["ce:initials"]) {
            Some(i) => format!("{surname} {i}"),
            None => surname,
        })
    })
}

fn format_ref(r: &Value) -> Option<String> {
    let authors: Vec<String> = many(&r["author-list"]["author"]).into_iter().filter_map(author).take(MAX_AUTHORS).collect();
    let title = text(&r["title"]);
    if authors.is_empty() && title.is_none() {
        // Books and unresolved items often carry only the citation as printed.
        let raw = text(&r["ref-fulltext"]).or_else(|| text(&r["ref-text"]))?;
        return Some(clean(&raw, MAX_REF_LEN)).filter(|s| !s.is_empty());
    }
    let mut parts: Vec<String> = Vec::new();
    if !authors.is_empty() {
        parts.push(authors.join(", "));
    }
    parts.extend(title);
    let year = text(&r["prism:coverDate"]).and_then(|d| d.get(..4).map(str::to_string)).filter(|y| y.chars().all(|c| c.is_ascii_digit()));
    let source = text(&r["sourcetitle"]);
    match (year, source) {
        (Some(y), Some(s)) => parts.push(format!("({y}) {s}")),
        (Some(y), None) => parts.push(format!("({y})")),
        (None, Some(s)) => parts.push(s),
        (None, None) => {}
    }
    let vip = &r["volisspag"];
    if let Some(vol) = text(&vip["voliss"]["@volume"]) {
        parts.push(match text(&vip["voliss"]["@issue"]) {
            Some(iss) => format!("{vol} ({iss})"),
            None => vol,
        });
    }
    match (text(&vip["pagerange"]["@first"]), text(&vip["pagerange"]["@last"])) {
        (Some(f), Some(l)) => parts.push(format!("pp. {f}-{l}")),
        (Some(f), None) => parts.push(format!("p. {f}")),
        _ => {}
    }
    if let Some(doi) = text(&r["ce:doi"]).or_else(|| text(&r["prism:doi"])) {
        parts.push(format!("DOI {doi}"));
    }
    Some(clean(&parts.join(", "), MAX_REF_LEN)).filter(|s| !s.is_empty())
}

#[cfg(test)]
#[path = "ref_tests.rs"]
mod tests;
