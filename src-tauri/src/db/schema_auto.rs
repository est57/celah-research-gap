//! V26: which matrix cells came from AI (researcher edits always win), documents already
//! sent for AI extraction, and how often each topic monitor runs on its own.

pub const V26: &str = r#"
ALTER TABLE paper_matrix ADD COLUMN source TEXT NOT NULL DEFAULT 'user' CHECK (source IN ('user', 'ai'));
CREATE TABLE matrix_ai_checked (
    paper_id   INTEGER PRIMARY KEY REFERENCES papers(id) ON DELETE CASCADE,
    checked_at TEXT NOT NULL DEFAULT (datetime('now'))
);
ALTER TABLE watches ADD COLUMN auto_days INTEGER NOT NULL DEFAULT 0 CHECK (auto_days IN (0, 1, 7));
"#;
