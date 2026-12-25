//! V37: what AI read in an attached PDF. Every cell keeps the sentence it rests on and its
//! page, both found in the PDF itself. Quotes found by AI sit next to those found by rule.

pub const V37: &str = r#"
CREATE TABLE pdf_ai_cells (
    paper_id INTEGER NOT NULL REFERENCES papers(id) ON DELETE CASCADE,
    col      TEXT NOT NULL CHECK (col IN ('aim', 'method', 'data', 'result', 'limitation')),
    text     TEXT NOT NULL,
    page     INTEGER NOT NULL,
    quote    TEXT NOT NULL,
    PRIMARY KEY (paper_id, col)
) WITHOUT ROWID;
ALTER TABLE paper_quotes ADD COLUMN source TEXT NOT NULL DEFAULT 'rule' CHECK (source IN ('rule', 'ai'));
-- Set when AI has read this PDF.
ALTER TABLE paper_pdfs ADD COLUMN ai_model TEXT;
ALTER TABLE paper_pdfs ADD COLUMN ai_read_at TEXT;
"#;
