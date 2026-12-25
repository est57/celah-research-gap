//! Which document of the collection a PDF belongs to. Only strong evidence at the top of the
//! first page counts as sure: an editorial or a correction also names the article it is about.

use super::words;
use crate::db::insert::title_key;
use std::collections::HashSet;

/// Letters and digits at the top of page 1 where an article's own title stands.
const TOP_KEY: usize = 1_500;
const TOP_CHARS: usize = 2_500;
/// Shorter titles ("Deep learning") occur by chance.
const MIN_KEY: usize = 25;
const MIN_WORDS: usize = 4;
const MAX_CANDIDATES: usize = 5;
/// Words before a title that make the PDF a text about that article.
const ABOUT: [&str; 7] = ["commenton", "commentson", "correction", "erratum", "corrigendum", "retraction", "replyto"];
const ABOUT_REACH: usize = 60;

/// A document of the collection.
pub struct Known {
    pub id: i64,
    pub doi: Option<String>,
    pub title: String,
}

#[derive(Debug, PartialEq)]
pub enum Match {
    Sure(i64),
    /// Best candidates first; empty when nothing fits.
    Unsure(Vec<i64>),
}

struct Hit<'a> {
    known: &'a Known,
    key: String,
    doi: bool,
    /// The whole title stands at the top of page 1, and not as the subject of a comment.
    title: bool,
    about: bool,
    /// Most of the title's words stand near the top.
    alike: bool,
    share: f64,
}

/// PDFs often store "fi" and "fl" as one character.
fn plain(text: &str) -> String {
    text.replace('\u{fb00}', "ff").replace('\u{fb01}', "fi").replace('\u{fb02}', "fl").replace('\u{fb03}', "ffi").replace('\u{fb04}', "ffl").to_lowercase()
}

fn key_of(text: &str) -> String {
    // Not `title_key`, which is cut to the length of a title.
    text.chars().filter(|c| c.is_alphanumeric()).collect()
}

/// `doi` as a whole: not the start of a longer one, nor the article's supplement (".s001").
fn has_doi(text: &str, doi: &str) -> bool {
    text.match_indices(doi).any(|(at, _)| {
        let mut after = text[at + doi.len()..].chars();
        let next = after.next();
        let joined = next.is_some_and(|c| matches!(c, '.' | '-' | '/' | '_')) && after.next().is_some_and(char::is_alphanumeric);
        !joined && !next.is_some_and(char::is_alphanumeric) && !text[..at].ends_with(|c: char| c.is_ascii_digit())
    })
}

fn hit<'a>(known: &'a Known, head: &str, unbroken: &str, top_key: &str, top_words: &HashSet<String>) -> Option<Hit<'a>> {
    let key = title_key(&plain(&known.title));
    let doi = known.doi.as_deref().filter(|d| d.len() > 8).is_some_and(|d| has_doi(head, d) || has_doi(unbroken, d));
    let at = (key.chars().count() >= MIN_KEY).then(|| top_key.find(&key)).flatten();
    let about = at.is_some_and(|i| {
        let before: String = top_key[..i].chars().rev().take(ABOUT_REACH).collect::<Vec<_>>().into_iter().rev().collect();
        ABOUT.iter().any(|w| before.contains(w))
    });
    let wanted = words(&plain(&known.title));
    let share = if wanted.is_empty() { 0.0 } else { wanted.iter().filter(|w| top_words.contains(*w)).count() as f64 / wanted.len() as f64 };
    let alike = wanted.len() >= MIN_WORDS && share >= 0.7;
    (doi || at.is_some() || alike).then_some(Hit { known, key, doi, title: at.is_some() && !about, about, alike, share })
}

pub fn find(pages: &[String], collection: &[Known]) -> Match {
    let head = pages.iter().take(2).map(|p| plain(p)).collect::<Vec<_>>().join("\n");
    let unbroken = head.replace('\n', "");
    let first = plain(pages.first().map(String::as_str).unwrap_or_default());
    let top_key: String = key_of(&first).chars().take(TOP_KEY).collect();
    let top: String = first.chars().take(TOP_CHARS).collect();
    let top_words: HashSet<String> = words(&top.replace("-\n", "")).into_iter().collect();
    let mut hits: Vec<Hit> = collection.iter().filter_map(|k| hit(k, &head, &unbroken, &top_key, &top_words)).collect();

    // "Deep learning for X" also stands inside "Deep learning for X: a review".
    let titles: Vec<String> = hits.iter().filter(|h| h.title).map(|h| h.key.clone()).collect();
    for h in &mut hits {
        h.title = h.title && !titles.iter().any(|t| t.len() > h.key.len() && t.contains(&h.key));
    }
    let titled: Vec<&Hit> = hits.iter().filter(|h| h.title).collect();
    let both: Vec<&Hit> = hits.iter().filter(|h| h.doi && !h.about && (h.title || h.alike)).collect();
    let sure = match (titled.as_slice(), both.as_slice()) {
        ([t], b) if b.is_empty() || b.iter().any(|h| h.known.id == t.known.id) => Some(t.known.id),
        // The same title twice, such as a preprint and its article: the DOI decides.
        (t, [b]) if t.is_empty() || t.iter().any(|h| h.known.id == b.known.id) => Some(b.known.id),
        _ => None,
    };
    if let Some(id) = sure {
        return Match::Sure(id);
    }
    hits.sort_by(|a, b| (b.title, b.doi).cmp(&(a.title, a.doi)).then(b.share.total_cmp(&a.share)).then(a.known.id.cmp(&b.known.id)));
    Match::Unsure(hits.iter().take(MAX_CANDIDATES).map(|h| h.known.id).collect())
}

#[cfg(test)]
#[path = "matching_tests.rs"]
mod tests;
