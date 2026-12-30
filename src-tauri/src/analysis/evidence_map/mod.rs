//! Evidence map: two axes of the collection crossed (method by population, method by
//! place), so what is rarely combined shows as a cell. A cell is judged only against what
//! its row and column predict; an empty cell alone says nothing.

pub mod ai;
mod chance;
mod classify;
mod docs;
mod place;
mod saved;
pub mod search;
pub mod templates;
mod text;
#[cfg(test)]
mod ai_tests;
#[cfg(test)]
mod cells_tests;
#[cfg(test)]
mod tests;

pub use docs::{documents, DocPage, Pick};
pub use place::code_of;
pub use saved::{both_used, saved, SavedCell};

use crate::db::facets::{self, Axis, Mark};
use crate::error::AppResult;
use classify::{read, Placed};
use rusqlite::Connection;
use serde::Serialize;

/// Below this expected count an empty cell may be chance.
const JUDGED: f64 = 3.0;
/// At most this share of the expected count is rare.
const MAX_RATIO: f64 = 0.5;
/// A rare cell counts only when chance alone makes one this rare at most this often.
const MAX_CHANCE: f64 = 0.05;
/// Share of documents that must be read on both axes before any cell counts as a candidate.
const MIN_COVERAGE: f64 = 0.6;

/// The rule in words, for exported tables.
pub fn rule() -> String {
    format!(
        "Expected = row total x column total / documents known on both aspects. Gap candidate: expected at least {JUDGED}, documents at most {}% of expected, one-sided Fisher exact test at most {}% (per cell, not corrected for the number of cells), and coverage at least {}%.",
        MAX_RATIO * 100.0, MAX_CHANCE * 100.0, MIN_COVERAGE * 100.0
    )
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Filled,
    /// Rare against its prediction.
    Candidate,
    /// Rare, but too few documents are read to say so.
    Pending,
    /// Too little expected to judge, or rare in a way chance explains.
    Unsure,
    /// Ruled out by the researcher, so never counted as a gap.
    Irrelevant,
}

#[derive(Serialize, Debug)]
pub struct Cell {
    pub observed: usize,
    pub expected: f64,
    pub state: State,
    /// Gap Explorer's key when the researcher saved this cell as a gap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap: Option<String>,
    /// Topic of that gap's literature checks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Map {
    pub documents: usize,
    /// Part of `both` that rests on AI for at least one axis.
    pub by_ai: usize,
    /// Documents read on both axes, on the row axis, and on the column axis. Those the
    /// researcher found not to state it are read, but carry no weight in the cells.
    pub both: usize,
    pub on_rows: usize,
    pub on_cols: usize,
    pub min_coverage: f64,
    /// Coverage reaches `min_coverage`.
    pub enough: bool,
    /// Row by row, in the order of the axes' categories.
    pub cells: Vec<Vec<Cell>>,
}

pub fn compute(conn: &Connection, row: i64, col: i64, within: Option<i64>) -> AppResult<Map> {
    let (r, c, placed) = read(conn, row, col, within)?;
    let mut map = cross(&r, &c, &placed);
    for mark in facets::cells(conn)? {
        let at = |a: &Axis| a.values.iter().position(|v| v.id == Some(mark.a) || v.id == Some(mark.b));
        let (Some(i), Some(j)) = (at(&r), at(&c)) else { continue };
        match mark.mark {
            Mark::Irrelevant => map.cells[i][j].state = State::Irrelevant,
            Mark::Gap => {
                map.cells[i][j].gap = Some(mark.key);
                map.cells[i][j].topic = Some(mark.topic);
            }
        }
    }
    Ok(map)
}

fn cross(r: &Axis, c: &Axis, placed: &[Placed]) -> Map {
    let read = |i: usize| placed.iter().filter(|p| p.axes[i].read()).count();
    let read_both = placed.iter().filter(|p| p.axes.iter().all(|a| a.read())).count();
    let by_ai = placed.iter().filter(|p| p.axes.iter().all(|a| a.read()) && p.axes.iter().any(|a| a.origin == "ai")).count();
    let both: Vec<&Placed> = placed.iter().filter(|p| p.axes.iter().all(|a| a.known)).collect();
    let enough = !placed.is_empty() && read_both as f64 >= MIN_COVERAGE * placed.len() as f64;
    let count = |axis: usize, id: Option<i64>| both.iter().filter(|p| p.axes[axis].has(id)).count();
    let cols: Vec<usize> = c.values.iter().map(|v| count(1, v.id)).collect();
    let ln = chance::ln_factorials(both.len());
    let cells = r.values.iter().map(|rv| {
        let total = count(0, rv.id);
        c.values.iter().zip(&cols).map(|(cv, &ct)| {
            let observed = both.iter().filter(|p| p.axes[0].has(rv.id) && p.axes[1].has(cv.id)).count();
            let expected = (total * ct) as f64 / both.len().max(1) as f64;
            let state = match (expected < JUDGED, observed as f64 <= MAX_RATIO * expected) {
                (true, _) => State::Unsure,
                (_, false) => State::Filled,
                _ if chance::at_most(&ln, total, ct, observed) > MAX_CHANCE => State::Unsure,
                _ if enough => State::Candidate,
                _ => State::Pending,
            };
            Cell { observed, expected: (expected * 10.0).round() / 10.0, state, gap: None, topic: None }
        }).collect()
    }).collect();
    Map { documents: placed.len(), both: read_both, by_ai, on_rows: read(0), on_cols: read(1), min_coverage: MIN_COVERAGE, enough, cells }
}
