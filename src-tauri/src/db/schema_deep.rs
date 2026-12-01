//! V28: deep checks of gaps (text evidence and feasibility) and conflicting claims found
//! between papers of a topic. Both are stored as checked JSON produced by the backend.

pub const V28: &str = r#"
CREATE TABLE gap_deep_checks (
    gap_key    TEXT PRIMARY KEY,
    result     TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE topic_conflicts (
    id          INTEGER PRIMARY KEY,
    topic_title TEXT NOT NULL,
    paper_a     INTEGER NOT NULL REFERENCES papers(id) ON DELETE CASCADE,
    paper_b     INTEGER NOT NULL REFERENCES papers(id) ON DELETE CASCADE,
    about       TEXT NOT NULL,
    claim_a     TEXT NOT NULL,
    claim_b     TEXT NOT NULL,
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX topic_conflicts_topic ON topic_conflicts (topic_title);
"#;
