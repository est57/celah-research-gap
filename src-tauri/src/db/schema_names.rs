//! V21: documents already looked up in OpenAlex for full author names.

pub const V21: &str = r#"
CREATE TABLE author_names_checked (
    paper_id   INTEGER PRIMARY KEY REFERENCES papers(id) ON DELETE CASCADE,
    checked_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;
