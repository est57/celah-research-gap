//! AI extraction for the literature matrix: documents still to send, and storing the
//! cells that came back. AI cells never replace what the researcher wrote.

use crate::analysis::matrix_extract::COLUMNS;
use crate::error::AppResult;
use rusqlite::{params, Connection};

const CELL: usize = 600;
const WAITING: &str = "FROM papers p WHERE COALESCE(p.abstract, '') <> ''
     AND p.id NOT IN (SELECT paper_id FROM screening WHERE decision = 'exclude')
     AND NOT EXISTS (SELECT 1 FROM matrix_ai_checked c WHERE c.paper_id = p.id)";

pub fn remaining(conn: &Connection) -> AppResult<i64> {
    Ok(conn.query_row(&format!("SELECT COUNT(*) {WAITING}"), [], |r| r.get(0))?)
}

/// (id, title, abstract) of documents not yet sent, most cited first (the matrix order).
pub fn waiting(conn: &Connection, limit: i64) -> AppResult<Vec<(i64, String, String)>> {
    let mut stmt = conn.prepare(&format!("SELECT p.id, p.title, substr(p.abstract, 1, 2500) {WAITING} ORDER BY p.cited_by DESC, p.id LIMIT ?1"))?;
    let rows = stmt.query_map(params![limit], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Stores cells (in COLUMNS order) for documents of `asked`; every asked document is
/// marked checked so it is not sent again. Returns the documents that got cells.
pub fn save(conn: &mut Connection, asked: &[i64], items: &[(i64, [String; 5])], model: &str) -> AppResult<usize> {
    let tx = conn.transaction()?;
    let mut filled = 0;
    {
        let mut put = tx.prepare_cached(
            "INSERT INTO paper_matrix (paper_id, col, text, source, model) SELECT id, ?2, ?3, 'ai', ?4 FROM papers WHERE id = ?1
             ON CONFLICT (paper_id, col) DO UPDATE SET text = excluded.text, model = excluded.model, updated_at = datetime('now') WHERE paper_matrix.source = 'ai'",
        )?;
        for (id, cells) in items.iter().filter(|(id, _)| asked.contains(id)) {
            let mut any = false;
            for (col, text) in COLUMNS.iter().zip(cells) {
                let text: String = text.trim().chars().filter(|c| !c.is_control()).take(CELL).collect();
                if !text.is_empty() {
                    any |= put.execute(params![id, col, text, model])? > 0;
                }
            }
            filled += usize::from(any);
        }
        let mut mark = tx.prepare_cached("INSERT OR IGNORE INTO matrix_ai_checked (paper_id) VALUES (?1)")?;
        for id in asked {
            mark.execute(params![id])?;
        }
    }
    tx.commit()?;
    Ok(filled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{insert::insert_many, matrix, open_memory, papers::NewPaper};

    #[test]
    fn fills_cells_without_touching_researcher_edits() {
        let mut conn = open_memory();
        let p = NewPaper { ext_id: "a".into(), title: "Cough".into(), abstract_text: Some("This study aims to screen TB.".into()), ..Default::default() };
        insert_many(&mut conn, &[p], "Test").unwrap();
        let id = waiting(&conn, 10).unwrap()[0].0;
        matrix::save(&conn, id, "method", "my own method note").unwrap();
        let cells = ["Screen TB".to_string(), "CNN".into(), "300 coughs".into(), "AUC 0.9".into(), String::new()];
        assert_eq!(save(&mut conn, &[id], &[(id, cells), (999, Default::default())], "m").unwrap(), 1);
        let row = &matrix::page(&conn, "", 0, 50).unwrap().rows[0];
        assert_eq!((row.cells[0].as_str(), row.origin[0]), ("Screen TB", "ai"));
        assert_eq!((row.cells[1].as_str(), row.origin[1]), ("my own method note", "user"));
        assert_eq!(row.origin[4], "draft", "an empty AI cell keeps the draft");
        assert_eq!(remaining(&conn).unwrap(), 0);
    }
}
