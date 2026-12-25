use crate::error::AppResult;
use rusqlite::{params, Connection};
use serde::Serialize;

/// A paper ready to be stored. Strings are already sanitized and bounded.
#[derive(Default)]
pub struct NewPaper {
    /// Source-prefixed id, e.g. "openalex:W123", "wos:WOS:000123", "scopus:2-s2.0-85".
    pub ext_id: String,
    pub doi: Option<String>,
    pub title: String,
    pub year: Option<i32>,
    pub source_name: Option<String>,
    pub doc_type: Option<String>,
    pub cited_by: i64,
    /// Display form: "A; B; +n".
    pub authors: String,
    pub author_count: i64,
    /// Every author name, in byline order (stored in paper_authors).
    pub author_names: Vec<String>,
    /// Distinct affiliation countries (ISO alpha-2), first-seen order.
    pub countries: Vec<String>,
    /// Corresponding author's country, or the first author's when unknown.
    pub corresponding_country: Option<String>,
    pub has_affiliation: bool,
    pub abstract_text: Option<String>,
    /// Author keywords (DE).
    pub keywords: Option<String>,
    /// Indexer keywords (ID): Keywords Plus or Scopus index keywords.
    pub keywords_plus: Option<String>,
    /// Cited references (CR), one raw string each.
    pub refs: Vec<String>,
    /// Source ids of cited works, e.g. "openalex:W123" (OpenAlex referenced_works).
    pub cites: Vec<String>,
    /// Distinct institutions of the authors.
    pub affiliations: Vec<crate::geo::affil::Affiliation>,
    pub ref_count: i64,
    /// Journal ISSNs, normalized by `text::normalize_issns`.
    pub issn: Option<String>,
    /// Scopus ids per byline position, parallel to `author_names`; empty when the source
    /// has none.
    pub author_ids: Vec<AuthorId>,
}

/// Scopus author id and the id of the author's first affiliation, digits only.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AuthorId {
    pub scopus: Option<String>,
    pub afid: Option<String>,
}

/// A Scopus author or affiliation id: 5 to 15 digits, else None.
pub fn scopus_number(raw: &str) -> Option<String> {
    let s = raw.trim();
    ((5..=15).contains(&s.len()) && s.chars().all(|c| c.is_ascii_digit())).then(|| s.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaperRow {
    pub id: i64,
    pub title: String,
    pub authors: String,
    pub year: Option<i32>,
    pub source_name: Option<String>,
    pub doc_type: Option<String>,
    pub cited_by: i64,
    pub origin: String,
    /// The researcher's tags, "a; b", and whether a note is written.
    pub tags: Option<String>,
    pub has_note: bool,
    /// "retracted" or "concern" when a notice about the document is known.
    pub retraction: Option<String>,
    /// A PDF was attached and read.
    pub has_pdf: bool,
}

/// Escapes LIKE wildcards so user text is matched literally.
pub fn like_pattern(text: &str) -> String {
    let escaped = text.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
    format!("%{escaped}%")
}

const WHERE_FILTER: &str = "(?1 IS NULL OR title LIKE ?1 ESCAPE '\\'
    OR authors LIKE ?1 ESCAPE '\\' OR keywords LIKE ?1 ESCAPE '\\')
    AND (?2 IS NULL OR id IN (SELECT paper_id FROM paper_tags WHERE tag = ?2))";

/// One page of documents, optionally narrowed by text and by one of the researcher's tags.
pub fn list(conn: &Connection, filter: Option<&str>, tag: Option<&str>, limit: u32, offset: u32) -> AppResult<(Vec<PaperRow>, i64)> {
    let pattern = filter.map(like_pattern);
    let total: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM papers WHERE {WHERE_FILTER}"),
        params![pattern, tag],
        |r| r.get(0),
    )?;
    let mut stmt = conn.prepare(&format!(
        "SELECT id, title, authors, year, source_name, doc_type, cited_by, origin,
                (SELECT group_concat(tag, '; ') FROM (SELECT tag FROM paper_tags t WHERE t.paper_id = papers.id ORDER BY tag COLLATE NOCASE)),
                EXISTS (SELECT 1 FROM paper_notes n WHERE n.paper_id = papers.id AND n.note <> ''),
                (SELECT status FROM paper_retractions r WHERE r.paper_id = papers.id),
                EXISTS (SELECT 1 FROM paper_pdfs f WHERE f.paper_id = papers.id)
         FROM papers WHERE {WHERE_FILTER} ORDER BY cited_by DESC, id ASC LIMIT ?3 OFFSET ?4"
    ))?;
    let rows = stmt
        .query_map(params![pattern, tag, limit, offset], |r| {
            Ok(PaperRow {
                id: r.get(0)?,
                title: r.get(1)?,
                authors: r.get(2)?,
                year: r.get(3)?,
                source_name: r.get(4)?,
                doc_type: r.get(5)?,
                cited_by: r.get(6)?,
                origin: r.get(7)?,
                tags: r.get(8)?,
                has_note: r.get(9)?,
                retraction: r.get(10)?,
                has_pdf: r.get(11)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok((rows, total))
}

#[cfg(test)]
mod tests;
