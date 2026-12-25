//! V34: retraction lookups in Crossref (which carries the Retraction Watch data), one row
//! per checked document. `due` marks rows the researcher asked to check again.

pub const V34: &str = r#"
CREATE TABLE paper_retractions (
    paper_id   INTEGER PRIMARY KEY REFERENCES papers(id) ON DELETE CASCADE,
    known      INTEGER NOT NULL,
    status     TEXT CHECK (status IN ('retracted', 'concern')),
    notice_doi TEXT,
    noticed_on TEXT,
    due        INTEGER NOT NULL DEFAULT 0,
    checked_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;
