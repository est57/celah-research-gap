//! V39: the evidence map. An axis (method, population, place) has categories, each found
//! in the text by its terms. The researcher's own entries and the AI's answers are stored per
//! document; the rest is read from the title and abstract when the map is drawn. Cells carry the
//! researcher's verdict: saved as a gap, or not relevant.

pub const V39: &str = r#"
CREATE TABLE facet_axes (
    id       INTEGER PRIMARY KEY,
    position INTEGER NOT NULL,
    name     TEXT NOT NULL,
    kind     TEXT NOT NULL CHECK (kind IN ('terms', 'country'))
);
CREATE TABLE facet_values (
    id       INTEGER PRIMARY KEY,
    axis_id  INTEGER NOT NULL REFERENCES facet_axes(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    name     TEXT NOT NULL,
    code     TEXT,
    terms    TEXT NOT NULL DEFAULT ''
);
CREATE INDEX facet_values_axis ON facet_values(axis_id);
CREATE TABLE paper_facet_set (
    paper_id   INTEGER NOT NULL REFERENCES papers(id) ON DELETE CASCADE,
    axis_id    INTEGER NOT NULL REFERENCES facet_axes(id) ON DELETE CASCADE,
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (paper_id, axis_id)
) WITHOUT ROWID;
CREATE TABLE paper_facets (
    paper_id INTEGER NOT NULL REFERENCES papers(id) ON DELETE CASCADE,
    value_id INTEGER NOT NULL REFERENCES facet_values(id) ON DELETE CASCADE,
    PRIMARY KEY (paper_id, value_id)
) WITHOUT ROWID;
CREATE INDEX paper_facets_value ON paper_facets(value_id);
-- What AI answered for a document on an axis: categories with a quote each ('listed'),
-- something outside the categories ('other', with its quote), not stated ('none'), or an
-- answer without a quote that is in the text ('rejected', which counts as unread).
CREATE TABLE facet_ai (
    paper_id   INTEGER NOT NULL REFERENCES papers(id) ON DELETE CASCADE,
    axis_id    INTEGER NOT NULL REFERENCES facet_axes(id) ON DELETE CASCADE,
    outcome    TEXT NOT NULL CHECK (outcome IN ('listed', 'other', 'none', 'rejected')),
    quote      TEXT NOT NULL DEFAULT '',
    model      TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (paper_id, axis_id)
) WITHOUT ROWID;
CREATE TABLE facet_ai_values (
    paper_id INTEGER NOT NULL REFERENCES papers(id) ON DELETE CASCADE,
    value_id INTEGER NOT NULL REFERENCES facet_values(id) ON DELETE CASCADE,
    quote    TEXT NOT NULL,
    PRIMARY KEY (paper_id, value_id)
) WITHOUT ROWID;
CREATE INDEX facet_ai_values_value ON facet_ai_values(value_id);
-- A cell the researcher saved as a gap or ruled out; value_a < value_b, so it is the
-- same cell whichever aspect is the row.
CREATE TABLE facet_cells (
    value_a    INTEGER NOT NULL REFERENCES facet_values(id) ON DELETE CASCADE,
    value_b    INTEGER NOT NULL REFERENCES facet_values(id) ON DELETE CASCADE,
    mark       TEXT NOT NULL CHECK (mark IN ('gap', 'irrelevant')),
    gap_key    TEXT NOT NULL DEFAULT '',
    topic      TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (value_a, value_b),
    CHECK (value_a < value_b)
) WITHOUT ROWID;
"#;
