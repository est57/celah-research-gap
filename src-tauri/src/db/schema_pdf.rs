//! V35: quotes read from PDFs the researcher attached. The file and its full text are not
//! kept, only the sentences about limitations and open questions with their page.

pub const V35: &str = r#"
CREATE TABLE paper_pdfs (
    paper_id    INTEGER PRIMARY KEY REFERENCES papers(id) ON DELETE CASCADE,
    file_name   TEXT NOT NULL,
    pages       INTEGER NOT NULL,
    title_found INTEGER NOT NULL,
    attached_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE paper_quotes (
    paper_id INTEGER NOT NULL REFERENCES papers(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    page     INTEGER NOT NULL,
    kind     TEXT NOT NULL CHECK (kind IN ('gap', 'limitation')),
    text     TEXT NOT NULL,
    PRIMARY KEY (paper_id, position)
) WITHOUT ROWID;
"#;
