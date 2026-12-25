//! Tables of the replication package as CSV, each a fixed query over the project database.
//! Cells that a spreadsheet would run as a formula are neutralised.

use super::csv_out::safe_cell;
use crate::error::{AppError, AppResult};
use rusqlite::types::ValueRef;
use rusqlite::Connection;

/// (file name, header, SQL). The SQL is fixed text; nothing comes from the caller.
pub const TABLES: [(&str, &[&str], &str); 9] = [
    ("searches.csv", &["query", "sources", "year_from", "year_to", "doc_type", "max_results", "results", "searched_at_utc"],
        "SELECT query, sources, year_from, year_to, doc_type, max_results, results, at FROM search_log ORDER BY id"),
    ("imports.csv", &["origin", "records_read", "new_documents", "duplicates", "imported_at_utc"],
        "SELECT origin, fetched, inserted, duplicates, at FROM import_log ORDER BY id"),
    ("monitors.csv", &["query", "sources", "year_from", "max_results", "auto_days", "last_run_utc"],
        "SELECT query, sources, year_from, max_results, auto_days, last_run_at FROM watches ORDER BY id"),
    ("screening.csv", &["document_id", "doi", "title", "decision", "reason", "note", "decided_at_utc", "ai_suggestion", "ai_reason", "ai_model"],
        "SELECT p.id, p.doi, p.title, COALESCE(s.decision, ''), COALESCE(s.reason, ''), COALESCE(s.note, ''), COALESCE(s.decided_at, ''),
                COALESCE(a.suggestion, ''), COALESCE(a.reason, ''), COALESCE(a.model, '')
         FROM papers p LEFT JOIN screening s ON s.paper_id = p.id LEFT JOIN screening_ai a ON a.paper_id = p.id ORDER BY p.id"),
    ("agreement_check.csv", &["document_id", "ai_suggestion", "researcher_blind_decision", "decided_at_utc"],
        "SELECT paper_id, ai, COALESCE(human, ''), COALESCE(decided_at, '') FROM agreement_samples ORDER BY rowid"),
    ("dual_screening.csv", &["document_id", "researcher_1", "researcher_2", "researcher_2_reason", "researcher_2_note", "difference_settled_at_utc", "final_decision"],
        "SELECT d.paper_id, COALESCE(d.first, ''), d.second, d.second_reason, d.second_note, COALESCE(d.resolved_at, ''), COALESCE(s.decision, '')
         FROM dual_docs d LEFT JOIN screening s ON s.paper_id = d.paper_id WHERE d.second IS NOT NULL ORDER BY d.paper_id"),
    ("pdf_ai_readings.csv", &["document_id", "column", "text", "pdf_page", "quote_from_pdf", "model", "read_at_utc"],
        "SELECT c.paper_id, c.col, c.text, c.page, c.quote, COALESCE(p.ai_model, ''), COALESCE(p.ai_read_at, '')
         FROM pdf_ai_cells c LEFT JOIN paper_pdfs p ON p.paper_id = c.paper_id ORDER BY c.paper_id, c.col"),
    ("keyword_synonyms.csv", &["merged_keyword", "counted_as"],
        "SELECT from_label, to_label FROM keyword_synonyms ORDER BY to_label, from_label"),
    ("agent_steps.csv", &["run_id", "tool", "arguments", "outcome", "approved", "at_utc", "ai_model"],
        "SELECT run_id, tool, arguments, outcome, CASE approved WHEN 1 THEN 'yes' WHEN 0 THEN 'no' ELSE '' END, created_at, COALESCE(model, 'not recorded') FROM agent_steps ORDER BY id"),
];

/// One query as CSV bytes with a UTF-8 byte order mark for Excel.
pub fn csv(conn: &Connection, header: &[&str], sql: &str) -> AppResult<Vec<u8>> {
    let mut out = Vec::from(&b"\xEF\xBB\xBF"[..]);
    {
        let mut w = csv::Writer::from_writer(&mut out);
        w.write_record(header).map_err(|_| AppError::Internal)?;
        let mut stmt = conn.prepare(sql)?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            let mut cells = Vec::with_capacity(header.len());
            for i in 0..header.len() {
                cells.push(match r.get_ref(i)? {
                    ValueRef::Null => String::new(),
                    ValueRef::Integer(v) => v.to_string(),
                    ValueRef::Real(v) => v.to_string(),
                    ValueRef::Text(t) | ValueRef::Blob(t) => safe_cell(&String::from_utf8_lossy(t)),
                });
            }
            w.write_record(&cells).map_err(|_| AppError::Internal)?;
        }
        w.flush().map_err(|_| AppError::Internal)?;
    }
    Ok(out)
}

/// Ids of the documents the analyses use (after filter and screening), one per line.
pub fn analysed_ids(analysis: &Connection) -> AppResult<Vec<u8>> {
    let mut stmt = analysis.prepare("SELECT id FROM papers ORDER BY id")?;
    let ids: Vec<i64> = stmt.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
    Ok(format!("document_id\n{}\n", ids.iter().map(i64::to_string).collect::<Vec<_>>().join("\n")).into_bytes())
}
