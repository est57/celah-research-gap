//! V23: documents already looked up in OpenAlex for missing keywords and abstracts.

pub const V23: &str = r#"
CREATE TABLE meta_checked (
    paper_id   INTEGER PRIMARY KEY REFERENCES papers(id) ON DELETE CASCADE,
    checked_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;
