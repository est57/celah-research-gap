//! V31: documents already looked up in the Scopus Abstract Retrieval API for their
//! reference lists, so a run never asks for the same document twice.

pub const V31: &str = r#"
CREATE TABLE scopus_refs_checked (
    paper_id   INTEGER PRIMARY KEY REFERENCES papers(id) ON DELETE CASCADE,
    checked_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;

/// V32: journal metrics from the Scopus Serial Title API, one row per ISSN (found = 0
/// marks an ISSN Scopus does not know), and the Scopus author and affiliation ids of
/// each byline position, from Scopus searches and CSV exports.
pub const V32: &str = r#"
CREATE TABLE scopus_serials (
    issn           TEXT PRIMARY KEY,
    found          INTEGER NOT NULL,
    title          TEXT,
    source_id      TEXT,
    citescore      REAL,
    citescore_year INTEGER,
    snip           REAL,
    sjr            REAL,
    metric_year    INTEGER,
    percentile     INTEGER,
    quartile       TEXT,
    subjects       TEXT,
    checked_at     TEXT NOT NULL DEFAULT (datetime('now'))
) WITHOUT ROWID;
ALTER TABLE paper_authors ADD COLUMN scopus_id TEXT;
ALTER TABLE paper_authors ADD COLUMN scopus_afid TEXT;
CREATE INDEX paper_authors_scopus ON paper_authors(scopus_id) WHERE scopus_id IS NOT NULL;
"#;

/// V33: the Scopus affiliation id of each stored institution, so name variants of one
/// institution ("Univ. of Dhaka", "University of Dhaka") count as one.
pub const V33: &str = r#"
ALTER TABLE paper_affiliations ADD COLUMN scopus_afid TEXT;
CREATE INDEX paper_affiliations_scopus ON paper_affiliations(scopus_afid) WHERE scopus_afid IS NOT NULL;
"#;
