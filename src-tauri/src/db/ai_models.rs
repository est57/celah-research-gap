//! Which AI models left results in this project, read from what is stored with each result.
//! A result without a stored model is reported as such, never filled in from the settings.

use crate::error::AppResult;
use rusqlite::Connection;
use serde::Serialize;

/// Models behind one kind of result, most used first.
#[derive(Serialize, Default, Debug, PartialEq)]
pub struct Models {
    pub names: Vec<String>,
    /// Some results carry no model name.
    pub unrecorded: bool,
}

#[derive(Serialize)]
pub struct ModelsByUse {
    pub screening: Models,
    pub matrix: Models,
    pub pdf: Models,
    pub evidence: Models,
    pub vectors: Models,
    pub drafts: Models,
    /// Deep checks of gaps and conflicting findings.
    pub checks: Models,
    pub agent: Models,
}

/// `rows` is fixed text: a FROM clause (or subquery) with a `model` column.
fn count(conn: &Connection, rows: &str) -> AppResult<Models> {
    let mut stmt = conn.prepare(&format!("SELECT model {rows} GROUP BY model ORDER BY COUNT(*) DESC, model"))?;
    let found: Vec<Option<String>> = stmt.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
    let mut out = Models::default();
    for model in found {
        match model {
            Some(m) if !m.is_empty() => out.names.push(m),
            _ => out.unrecorded = true,
        }
    }
    Ok(out)
}

pub fn by_use(conn: &Connection) -> AppResult<ModelsByUse> {
    Ok(ModelsByUse {
        screening: count(conn, "FROM screening_ai")?,
        matrix: count(conn, "FROM paper_matrix m WHERE source = 'ai' AND NOT EXISTS
            (SELECT 1 FROM pdf_ai_cells c WHERE c.paper_id = m.paper_id AND c.col = m.col AND c.text = m.text)")?,
        pdf: count(conn, "FROM (SELECT ai_model AS model FROM paper_pdfs WHERE ai_model IS NOT NULL)")?,
        evidence: count(conn, "FROM facet_ai")?,
        vectors: count(conn, "FROM paper_embeddings")?,
        drafts: count(conn, "FROM review_drafts")?,
        checks: count(conn, "FROM (SELECT model FROM gap_deep_checks UNION ALL SELECT model FROM topic_conflicts)")?,
        agent: count(conn, "FROM agent_steps")?,
    })
}

impl ModelsByUse {
    /// Every model once, and whether some result has none.
    pub fn all(&self) -> Models {
        let mut out = Models::default();
        for m in [&self.screening, &self.matrix, &self.pdf, &self.evidence, &self.drafts, &self.checks, &self.vectors, &self.agent] {
            out.unrecorded |= m.unrecorded;
            for name in &m.names {
                if !out.names.contains(name) {
                    out.names.push(name.clone());
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{agent_log, deep_checks, matrix, matrix_ai, open_memory, review_drafts};

    #[test]
    fn names_the_model_stored_with_each_result() {
        let mut conn = open_memory();
        for id in [1, 2, 3] {
            conn.execute("INSERT INTO papers (id, ext_id, title, abstract, origin) VALUES (?1, ?1, 'T', 'A', 'X')", [id]).unwrap();
        }
        assert_eq!(by_use(&conn).unwrap().all(), Models::default(), "nothing used, nothing named");
        // A cell from before V38, and one the researcher took over later.
        conn.execute("INSERT INTO paper_matrix (paper_id, col, text, source) VALUES (1, 'aim', 'old', 'ai')", []).unwrap();
        let cells = |s: &str| [s.to_string(), s.into(), String::new(), String::new(), String::new()];
        matrix_ai::save(&mut conn, &[2, 3], &[(2, cells("x")), (3, cells("y"))], "new-model").unwrap();
        matrix::save(&conn, 3, "aim", "mine").unwrap();
        let m = by_use(&conn).unwrap();
        assert_eq!(m.matrix, Models { names: vec!["new-model".into()], unrecorded: true });
        let left: i64 = conn.query_row("SELECT COUNT(*) FROM paper_matrix WHERE source = 'user' AND model IS NOT NULL", [], |r| r.get(0)).unwrap();
        assert_eq!(left, 0, "a cell the researcher wrote names no model");
        // Sent again, the old cell gets its model.
        matrix_ai::save(&mut conn, &[1], &[(1, cells("again"))], "new-model").unwrap();
        assert!(!by_use(&conn).unwrap().matrix.unrecorded);

        review_drafts::save(&conn, "T", &["p".into()], &[], "writer").unwrap();
        deep_checks::save(&conn, "k", &"r", "checker").unwrap();
        agent_log::record(&conn, "r", "t", "{}", "ok", None, "planner").unwrap();
        assert_eq!(by_use(&conn).unwrap().all(), Models { names: ["new-model", "writer", "checker", "planner"].map(String::from).to_vec(), unrecorded: false });
    }
}
