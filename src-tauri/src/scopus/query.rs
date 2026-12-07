//! Builds the Scopus Search query from the researcher's words. Scopus joins bare words with
//! an implied AND, so a typed question ("how can ... ?") would demand every word, and "?"
//! is a wildcard there. Plain text therefore loses question words and punctuation, while
//! text written with operators, quotes or brackets is kept as typed once it is well formed.

use crate::search::SearchQuery;

/// Function words of a typed question or title, in English and Indonesian. A word written
/// in capitals (CAN, IT) is taken as an acronym and kept.
const STOP: &[&str] = &[
    "how", "what", "why", "which", "when", "where", "who", "whether", "does", "do", "did", "is", "are", "was", "were",
    "can", "could", "should", "would", "will", "the", "a", "an", "of", "for", "in", "on", "to", "with", "by", "from",
    "into", "about", "using", "use", "and", "bagaimana", "apa", "apakah", "mengapa", "kenapa", "untuk", "dan", "yang",
    "dengan", "pada", "di", "ke", "dari", "dalam", "terhadap", "menggunakan", "sebagai", "oleh",
];

fn type_clause(doc_type: &str) -> Option<&'static str> {
    match doc_type {
        "article" => Some(" AND DOCTYPE(ar)"),
        "review" => Some(" AND DOCTYPE(re)"),
        "proceedings" => Some(" AND DOCTYPE(cp)"),
        "book-chapter" => Some(" AND DOCTYPE(ch)"),
        _ => None,
    }
}

/// The researcher's words inside TITLE-ABS-KEY, with the year range and document type.
pub fn build_query(q: &SearchQuery) -> String {
    let mut query = format!("TITLE-ABS-KEY({}) AND PUBYEAR > {} AND PUBYEAR < {}", tidy(&q.text), q.year_from - 1, q.year_to + 1);
    query.extend(q.doc_type.and_then(type_clause));
    query
}

/// True when every `open` is closed in order, so the text cannot close TITLE-ABS-KEY early.
/// Braces (exact phrases) may not nest.
fn paired(text: &str, open: char, close: char, max_depth: i32) -> bool {
    let mut depth = 0;
    for c in text.chars() {
        depth += i32::from(c == open) - i32::from(c == close);
        if !(0..=max_depth).contains(&depth) {
            return false;
        }
    }
    depth == 0
}

fn is_operator(word: &str) -> bool {
    matches!(word, "AND" | "OR" | "NOT") || word.starts_with("W/") || word.starts_with("PRE/")
}

/// Plain text: no quotes, brackets or operators in capitals.
fn is_plain(text: &str) -> bool {
    !text.contains(['"', '{', '(']) && !text.split_whitespace().any(|w| is_operator(&w.to_uppercase()) && w.chars().all(|c| !c.is_lowercase()))
}

fn plain_words(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().map(|w| w.trim_matches(|c: char| "?!.,;:".contains(c))).filter(|w| !w.is_empty()).collect();
    let kept: Vec<&str> = words.iter().copied().filter(|w| !STOP.contains(&w.to_lowercase().as_str()) || w.chars().all(|c| !c.is_lowercase())).collect();
    if kept.is_empty() { words.join(" ") } else { kept.join(" ") }
}

/// Drops operators left at the start or end ("tinyml AND"), which Scopus cannot read.
fn trim_operators(text: &str) -> String {
    let mut words: Vec<&str> = text.split_whitespace().collect();
    while words.first().is_some_and(|w| is_operator(&w.to_uppercase())) {
        words.remove(0);
    }
    while words.last().is_some_and(|w| is_operator(&w.to_uppercase())) {
        words.pop();
    }
    words.join(" ")
}

/// Makes the researcher's text a well-formed Scopus expression.
pub(super) fn tidy(raw: &str) -> String {
    let mut text: String = raw.chars().filter(|c| !matches!(c, '[' | ']')).collect();
    if text.matches('"').count() % 2 == 1 {
        text.retain(|c| c != '"');
    }
    if !paired(&text, '{', '}', 1) {
        text.retain(|c| !matches!(c, '{' | '}'));
    }
    if !paired(&text, '(', ')', i32::MAX) {
        text.retain(|c| !matches!(c, '(' | ')'));
    }
    let text = if is_plain(&text) { plain_words(&text) } else { text.replace("()", " ") };
    let text = trim_operators(&text);
    if text.is_empty() {
        raw.chars().filter(|c| c.is_alphanumeric() || c.is_whitespace()).collect::<String>().trim().to_string()
    } else {
        text
    }
}

#[cfg(test)]
#[path = "query_tests.rs"]
mod tests;
