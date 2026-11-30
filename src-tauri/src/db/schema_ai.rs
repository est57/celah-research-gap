//! V25: AI screening suggestions with the criteria they were made for, and abstract
//! embeddings for semantic topics. Suggestions never replace the researcher's decision.

pub const V25: &str = r#"
CREATE TABLE screening_criteria (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    text       TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE screening_ai (
    paper_id   INTEGER PRIMARY KEY REFERENCES papers(id) ON DELETE CASCADE,
    suggestion TEXT NOT NULL CHECK (suggestion IN ('include', 'exclude', 'unsure')),
    reason     TEXT NOT NULL,
    model      TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE paper_embeddings (
    paper_id INTEGER PRIMARY KEY REFERENCES papers(id) ON DELETE CASCADE,
    model    TEXT NOT NULL,
    vector   BLOB NOT NULL
);
"#;
