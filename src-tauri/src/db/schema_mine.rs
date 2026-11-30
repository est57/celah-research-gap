//! V22: the researcher's own marks on workflow steps, and themes built from their own
//! uploaded literature (kept apart from the collection).

pub const V22: &str = r#"
CREATE TABLE workflow_marks (
    step       INTEGER PRIMARY KEY CHECK (step BETWEEN 0 AND 9),
    done       INTEGER NOT NULL DEFAULT 0,
    note       TEXT NOT NULL DEFAULT '',
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE own_themes (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL,
    terms      TEXT NOT NULL,
    documents  INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;
