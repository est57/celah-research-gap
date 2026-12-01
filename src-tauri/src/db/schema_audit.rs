//! V30: blind agreement checks between the researcher and AI screening suggestions, and a
//! log of every search query so a replication package can repeat the searches.

pub const V30: &str = r#"
CREATE TABLE agreement_samples (
    paper_id   INTEGER PRIMARY KEY REFERENCES papers(id) ON DELETE CASCADE,
    ai         TEXT NOT NULL CHECK (ai IN ('include', 'exclude', 'unsure')),
    human      TEXT CHECK (human IN ('include', 'exclude')),
    sampled_at TEXT NOT NULL DEFAULT (datetime('now')),
    decided_at TEXT
);
CREATE TABLE search_log (
    id          INTEGER PRIMARY KEY,
    query       TEXT NOT NULL,
    sources     TEXT NOT NULL,
    year_from   INTEGER NOT NULL,
    year_to     INTEGER NOT NULL,
    doc_type    TEXT,
    max_results INTEGER NOT NULL,
    results     TEXT NOT NULL,
    at          TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;
