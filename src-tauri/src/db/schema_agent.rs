//! V29: every step the research agent took, for the audit trail.

pub const V29: &str = r#"
CREATE TABLE agent_steps (
    id         INTEGER PRIMARY KEY,
    run_id     TEXT NOT NULL,
    tool       TEXT NOT NULL,
    arguments  TEXT NOT NULL,
    outcome    TEXT NOT NULL,
    approved   INTEGER,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX agent_steps_run ON agent_steps (run_id);
"#;
