//! Literature matrix rows: documents not excluded at screening, most cited first. Cells
//! the researcher edited come from `paper_matrix`; the rest are drafted from the abstract.

use super::screening::NOT_EXCLUDED;
use crate::analysis::matrix_extract::{extract, COLUMNS};
use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection};
use serde::Serialize;

pub const MAX_TEXT: usize = 2000;

/// id, title, year, authors, source, abstract.
type BaseRow = (i64, String, Option<i32>, String, Option<String>, String);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MatrixRow {
    pub paper_id: i64,
    pub title: String,
    pub year: Option<i32>,
    pub authors: String,
    pub source: Option<String>,
    pub cells: [String; 5],
    /// Per cell: "user" (written by the researcher), "pdf" or "ai" (filled by AI from the PDF
    /// or the abstract) or "draft" (a sentence of the abstract).
    pub origin: [&'static str; 5],
    /// For "pdf" cells: the sentence they rest on.
    pub sources: [Option<CellSource>; 5],
    /// The model behind an AI cell, for the replication package; None when not recorded.
    #[serde(skip)]
    pub models: [Option<String>; 5],
}

#[derive(Serialize)]
pub struct CellSource {
    /// Page in the PDF file, from 1.
    pub page: i64,
    pub quote: String,
}

#[derive(Serialize)]
pub struct MatrixPage {
    pub total: i64,
    pub rows: Vec<MatrixRow>,
}

/// `query` matches the title (case-insensitive); `limit` 0 means every row.
pub fn page(conn: &Connection, query: &str, offset: i64, limit: i64) -> AppResult<MatrixPage> {
    let pattern = format!("%{}%", query.trim().replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
    let filter = format!("FROM papers WHERE {NOT_EXCLUDED} AND title LIKE ?1 ESCAPE '\\'");
    let total = conn.query_row(&format!("SELECT COUNT(*) {filter}"), params![pattern], |r| r.get(0))?;
    let limit = if limit <= 0 { -1 } else { limit };
    let mut stmt = conn.prepare(&format!(
        "SELECT id, title, year, authors, source_name, COALESCE(abstract, '') {filter} ORDER BY cited_by DESC, id LIMIT ?2 OFFSET ?3"
    ))?;
    let base: Vec<BaseRow> = stmt
        .query_map(params![pattern, limit, offset.max(0)], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?
        .collect::<Result<_, _>>()?;
    let mut saved = conn.prepare_cached(
        "SELECT m.col, m.text, m.source, c.page, c.quote, m.model FROM paper_matrix m
         LEFT JOIN pdf_ai_cells c ON c.paper_id = m.paper_id AND c.col = m.col AND c.text = m.text AND m.source = 'ai'
         WHERE m.paper_id = ?1",
    )?;
    let mut rows = Vec::with_capacity(base.len());
    for (paper_id, title, year, authors, source, abs) in base {
        let mut cells = extract(&abs);
        let mut origin = ["draft"; 5];
        let mut sources = [const { None }; 5];
        let mut models = [const { None }; 5];
        for item in saved.query_map(params![paper_id], |r| {
            let source = r.get::<_, Option<i64>>(3)?.zip(r.get(4)?).map(|(page, quote)| CellSource { page, quote });
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, source, r.get(5)?))
        })? {
            let (col, text, from, source, model) = item?;
            if let Some(i) = COLUMNS.iter().position(|c| *c == col) {
                cells[i] = text;
                origin[i] = if source.is_some() { "pdf" } else if from == "ai" { "ai" } else { "user" };
                sources[i] = source;
                models[i] = model;
            }
        }
        rows.push(MatrixRow { paper_id, title, year, authors, source, cells, origin, sources, models });
    }
    Ok(MatrixPage { total, rows })
}

/// Saves one cell; an empty text removes the edit so the abstract draft shows again.
pub fn save(conn: &Connection, paper_id: i64, col: &str, text: &str) -> AppResult<()> {
    if !COLUMNS.contains(&col) {
        return Err(AppError::Invalid(crate::tr!("kolom matriks tidak dikenal", "unknown matrix column").into()));
    }
    let text = text.trim();
    if text.chars().count() > MAX_TEXT || text.chars().any(|c| c.is_control() && c != '\n') {
        return Err(AppError::Invalid(crate::tr!(format!("isi sel paling banyak {MAX_TEXT} karakter"), format!("a cell holds at most {MAX_TEXT} characters"))));
    }
    if text.is_empty() {
        conn.execute("DELETE FROM paper_matrix WHERE paper_id = ?1 AND col = ?2", params![paper_id, col])?;
    } else {
        let n = conn.execute(
            "INSERT INTO paper_matrix (paper_id, col, text) SELECT id, ?2, ?3 FROM papers WHERE id = ?1
             ON CONFLICT (paper_id, col) DO UPDATE SET text = excluded.text, source = 'user', model = NULL, updated_at = datetime('now')",
            params![paper_id, col, text],
        )?;
        if n == 0 {
            return Err(AppError::Invalid(crate::tr!("dokumen tidak ditemukan", "document not found").into()));
        }
    }
    Ok(())
}

/// Hands the cells the researcher wrote for a merged duplicate to the record kept, unless
/// they wrote that cell there too.
pub fn move_edits(conn: &Connection, keep: i64, drop: i64) -> AppResult<()> {
    conn.execute(
        "DELETE FROM paper_matrix WHERE paper_id = ?1 AND source = 'ai' AND col IN (SELECT col FROM paper_matrix WHERE paper_id = ?2 AND source = 'user')",
        params![keep, drop],
    )?;
    conn.execute("UPDATE OR IGNORE paper_matrix SET paper_id = ?1 WHERE paper_id = ?2 AND source = 'user'", params![keep, drop])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{insert::insert_many, open_memory, papers::NewPaper};

    #[test]
    fn drafts_from_the_abstract_until_edited() {
        let mut conn = open_memory();
        let p = NewPaper { ext_id: "a".into(), title: "Cough audio for TB".into(), abstract_text: Some("This study aims to screen tuberculosis by cough. The model achieved 90% accuracy.".into()), ..Default::default() };
        insert_many(&mut conn, &[p], "Test").unwrap();
        let id = page(&conn, "", 0, 50).unwrap().rows[0].paper_id;
        save(&conn, id, "method", "CNN on mel spectrograms").unwrap();
        let row = &page(&conn, "cough", 0, 50).unwrap().rows[0];
        assert!(row.cells[0].contains("aims") && row.origin[0] == "draft");
        assert_eq!((row.cells[1].as_str(), row.origin[1]), ("CNN on mel spectrograms", "user"));
        assert!(save(&conn, id, "method; DROP", "x").is_err());
        assert!(save(&conn, 999, "aim", "x").is_err());
        assert_eq!(page(&conn, "100%", 0, 50).unwrap().total, 0, "LIKE wildcards are escaped");
        save(&conn, id, "method", "  ").unwrap();
        assert_eq!(page(&conn, "", 0, 0).unwrap().rows[0].origin[1], "draft");
    }
}
