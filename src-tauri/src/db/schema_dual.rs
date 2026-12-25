//! V36: screening by two researchers, exchanged as files. The first researcher's project
//! holds the set it sent and both decisions; the second one's project holds the set it got.

pub const V36: &str = r#"
CREATE TABLE dual_set (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    token      TEXT NOT NULL,
    role       TEXT NOT NULL CHECK (role IN ('first', 'second')),
    share      INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE dual_docs (
    -- Id of the document in the first researcher's project; both files use it.
    ref           INTEGER PRIMARY KEY,
    paper_id      INTEGER NOT NULL REFERENCES papers(id) ON DELETE CASCADE,
    -- Decisions as made apart, before any difference was settled.
    first         TEXT CHECK (first IN ('include', 'exclude')),
    second        TEXT CHECK (second IN ('include', 'exclude')),
    second_reason TEXT NOT NULL DEFAULT '',
    second_note   TEXT NOT NULL DEFAULT '',
    resolved_at   TEXT
);
CREATE INDEX dual_docs_paper ON dual_docs(paper_id);
"#;
