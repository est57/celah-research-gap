//! The evidence map as CSV: one line per cell, each with the coverage and the rule behind its
//! status, so the file explains itself when it is read apart from Celah.

use super::csv_out::safe_cell;
use crate::analysis::evidence_map::{self, State};
use crate::db::facets;
use crate::error::{AppError, AppResult};
use rusqlite::Connection;

const HEADER: [&str; 15] = [
    "row_aspect", "row_category", "column_aspect", "column_category", "limited_to", "documents", "expected_documents", "status", "saved_as_gap",
    "documents_read_on_both_aspects", "of_these_read_by_ai", "documents_total", "coverage_percent", "minimum_coverage_percent", "rule",
];

fn status(s: State) -> &'static str {
    match s {
        State::Filled => "covered",
        State::Candidate => "gap candidate",
        State::Pending => "rare, coverage too low",
        State::Unsure => "cannot be judged",
        State::Irrelevant => "ruled out by the researcher",
    }
}

pub fn write(conn: &Connection, row: i64, col: i64, within: Option<i64>) -> AppResult<Vec<u8>> {
    let map = evidence_map::compute(conn, row, col, within)?;
    let axes = facets::axes(conn)?;
    let find = |id: i64| axes.iter().find(|a| a.id == id).ok_or(AppError::Internal);
    let (r, c) = (find(row)?, find(col)?);
    let limited = axes.iter().find_map(|a| a.values.iter().find(|v| within.is_some() && v.id == within).map(|v| format!("{}: {}", a.name, v.name))).unwrap_or_default();
    let pct = |x: f64| format!("{:.0}", x * 100.0);
    let mut out = Vec::from(&b"\xEF\xBB\xBF"[..]);
    let mut w = csv::Writer::from_writer(&mut out);
    w.write_record(HEADER).map_err(|_| AppError::Internal)?;
    for (rv, cells) in r.values.iter().zip(&map.cells) {
        for (cv, cell) in c.values.iter().zip(cells) {
            w.write_record([
                safe_cell(&r.name), safe_cell(&rv.name), safe_cell(&c.name), safe_cell(&cv.name), safe_cell(&limited),
                cell.observed.to_string(), format!("{:.1}", cell.expected), status(cell.state).into(), if cell.gap.is_some() { "yes" } else { "no" }.into(),
                map.both.to_string(), map.by_ai.to_string(), map.documents.to_string(), pct(map.both as f64 / map.documents.max(1) as f64), pct(map.min_coverage), evidence_map::rule(),
            ]).map_err(|_| AppError::Internal)?;
        }
    }
    w.flush().map_err(|_| AppError::Internal)?;
    drop(w);
    Ok(out)
}
