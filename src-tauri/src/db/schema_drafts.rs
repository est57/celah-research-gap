//! V27: literature-review drafts per topic, kept so they can be exported as chapter 2.

pub const V27: &str = r#"
CREATE TABLE review_drafts (
    id         INTEGER PRIMARY KEY,
    title      TEXT NOT NULL UNIQUE,
    paragraphs TEXT NOT NULL,
    refs       TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;
