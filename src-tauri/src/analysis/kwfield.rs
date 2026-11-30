//! Which text the keyword analyses read. Collections from Crossref, Semantic Scholar or
//! some exports have no keywords at all; they fall back to phrases of titles and abstracts
//! so the thematic map, networks and gap search still work.

use super::terms_with_label;
use super::words::text::{grams, key};
use crate::error::AppResult;
use rusqlite::Connection;

/// Below this share of documents with keywords, title and abstract phrases are used.
const MIN_KEYWORD_SHARE: f64 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    AuthorKeywords,
    KeywordsPlus,
    TitleTerms,
}

impl Field {
    /// SQL expression for the field; fixed text, never caller input. Title terms join the
    /// title and abstract with a line break so `terms` can tell them apart.
    pub fn column(self) -> &'static str {
        match self {
            Field::AuthorKeywords => "keywords",
            Field::KeywordsPlus => "keywords_plus",
            Field::TitleTerms => "COALESCE(title, '') || char(10) || COALESCE(abstract, '')",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Field::AuthorKeywords => crate::tr!("Kata kunci penulis", "Author keywords"),
            Field::KeywordsPlus => "Keywords Plus",
            Field::TitleTerms => crate::tr!("Istilah judul & abstrak", "Title & abstract terms"),
        }
    }

    /// (key, label) terms of one document's field value.
    pub fn terms(self, raw: Option<&str>) -> Vec<(String, String)> {
        if self != Field::TitleTerms {
            return terms_with_label(raw).collect();
        }
        let (title, abstract_) = raw.unwrap_or("").split_once('\n').unwrap_or((raw.unwrap_or(""), ""));
        // Title words and phrases, plus two-word phrases of the abstract.
        let mut out: Vec<String> = grams(title, 2);
        out.extend(grams(title, 1));
        out.extend(grams(abstract_, 2));
        out.into_iter().map(|g| (key(&g), g)).collect()
    }
}

/// The keyword field with more filled-in documents, preferring author keywords on a tie;
/// title and abstract terms when fewer than half of the documents have keywords.
pub fn best_field(conn: &Connection) -> AppResult<Field> {
    let (total, de, id): (i64, i64, i64) = conn.query_row(
        "SELECT COUNT(*), COUNT(NULLIF(keywords, '')), COUNT(NULLIF(keywords_plus, '')) FROM papers",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    if total > 0 && (de.max(id) as f64) < total as f64 * MIN_KEYWORD_SHARE {
        return Ok(Field::TitleTerms);
    }
    Ok(if de >= id { Field::AuthorKeywords } else { Field::KeywordsPlus })
}
