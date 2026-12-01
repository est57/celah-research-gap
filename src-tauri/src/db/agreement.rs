//! Blind agreement check: a random sample of documents that have an AI suggestion is
//! screened again by the researcher without seeing it; Cohen's kappa compares the two.

use crate::analysis::kappa::{cohen, Agreement};
use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection};
use serde::Serialize;

pub const MIN_SAMPLE: i64 = 10;
pub const MAX_SAMPLE: i64 = 200;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlindDoc {
    pub paper_id: i64,
    pub title: String,
    pub year: Option<i32>,
    pub abstract_text: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgreementState {
    pub sampled: i64,
    pub decided: i64,
    /// Suggestions the AI marked unsure; they are left out of kappa and reported apart.
    pub unsure: i64,
    pub available: i64,
    pub next: Option<BlindDoc>,
    pub result: Option<Agreement>,
}

/// Draws a new random sample, replacing the previous one.
pub fn start(conn: &mut Connection, size: i64) -> AppResult<i64> {
    if !(MIN_SAMPLE..=MAX_SAMPLE).contains(&size) {
        return Err(AppError::Invalid(crate::tr!(format!("ukuran sampel {MIN_SAMPLE} sampai {MAX_SAMPLE}"), format!("sample size {MIN_SAMPLE} to {MAX_SAMPLE}"))));
    }
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM agreement_samples", [])?;
    let n = tx.execute("INSERT INTO agreement_samples (paper_id, ai) SELECT paper_id, suggestion FROM screening_ai ORDER BY random() LIMIT ?1", params![size])?;
    tx.commit()?;
    Ok(n as i64)
}

pub fn decide(conn: &Connection, paper_id: i64, human: &str) -> AppResult<()> {
    if !matches!(human, "include" | "exclude") {
        return Err(AppError::Invalid(crate::tr!("keputusan tidak dikenal", "unknown decision").into()));
    }
    conn.execute("UPDATE agreement_samples SET human = ?2, decided_at = datetime('now') WHERE paper_id = ?1", params![paper_id, human])?;
    Ok(())
}

pub fn state(conn: &Connection) -> AppResult<AgreementState> {
    let count = |sql: &str| -> AppResult<i64> { Ok(conn.query_row(sql, [], |r| r.get(0))?) };
    let next = conn.query_row(
        "SELECT p.id, p.title, p.year, substr(p.abstract, 1, 3000) FROM agreement_samples s JOIN papers p ON p.id = s.paper_id
         WHERE s.human IS NULL ORDER BY s.rowid LIMIT 1",
        [],
        |r| Ok(BlindDoc { paper_id: r.get(0)?, title: r.get(1)?, year: r.get(2)?, abstract_text: r.get(3)? }),
    ).ok();
    let mut stmt = conn.prepare("SELECT ai, human FROM agreement_samples WHERE human IS NOT NULL AND ai <> 'unsure'")?;
    let pairs: Vec<(bool, bool)> = stmt.query_map([], |r| Ok((r.get::<_, String>(0)? == "include", r.get::<_, String>(1)? == "include")))?.collect::<Result<_, _>>()?;
    Ok(AgreementState {
        sampled: count("SELECT COUNT(*) FROM agreement_samples")?,
        decided: count("SELECT COUNT(*) FROM agreement_samples WHERE human IS NOT NULL")?,
        unsure: count("SELECT COUNT(*) FROM agreement_samples WHERE human IS NOT NULL AND ai = 'unsure'")?,
        available: count("SELECT COUNT(*) FROM screening_ai")?,
        next,
        result: cohen(&pairs),
    })
}
