//! V24: the literature matrix, one row of researcher-edited cells per document.

pub const V24: &str = r#"
CREATE TABLE paper_matrix (
    paper_id   INTEGER NOT NULL REFERENCES papers(id) ON DELETE CASCADE,
    col        TEXT NOT NULL CHECK (col IN ('aim', 'method', 'data', 'result', 'limitation')),
    text       TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (paper_id, col)
);
"#;
