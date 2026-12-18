//! How AI was used in this project, counted from what is stored, so it can be reported
//! honestly in a thesis or paper: suggestions made and followed, cells and drafts written,
//! agent steps approved, and the blind agreement check.

use super::agreement;
use crate::analysis::kappa::Agreement;
use crate::error::AppResult;
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiUsage {
    pub suggestions: i64,
    pub suggest_include: i64,
    pub suggest_exclude: i64,
    pub suggest_unsure: i64,
    /// Suggestions on documents the researcher has since decided, and how many matched.
    pub decided: i64,
    pub followed: i64,
    pub matrix_ai_cells: i64,
    pub matrix_user_cells: i64,
    pub vectors: i64,
    pub drafts: i64,
    pub deep_checks: i64,
    pub conflicts: i64,
    pub agent_runs: i64,
    pub agent_steps: i64,
    pub agent_approved: i64,
    pub agent_declined: i64,
    pub agreement: Option<Agreement>,
    pub agreement_unsure: i64,
    /// Chat, embedding and agent model: the ones stored with the results where there are any.
    pub models: [String; 3],
    pub first_use: Option<String>,
    pub last_use: Option<String>,
}

fn n(conn: &Connection, sql: &str) -> AppResult<i64> {
    Ok(conn.query_row(sql, [], |r| r.get(0))?)
}

/// The model used most for stored suggestions and vectors, else the current provider's.
fn models(conn: &Connection) -> AppResult<[String; 3]> {
    let p = crate::ai::current();
    let most = |sql: &str, fallback: &str| -> AppResult<String> {
        let m: Option<String> = conn.query_row(sql, [], |r| r.get(0)).optional()?;
        Ok(m.unwrap_or_else(|| fallback.to_string()))
    };
    Ok([
        most("SELECT model FROM screening_ai GROUP BY model ORDER BY COUNT(*) DESC LIMIT 1", p.chat_model())?,
        most("SELECT model FROM paper_embeddings GROUP BY model ORDER BY COUNT(*) DESC LIMIT 1", p.embed_model())?,
        p.agent_model().to_string(),
    ])
}

pub fn usage(conn: &Connection) -> AppResult<AiUsage> {
    let a = agreement::state(conn)?;
    let dates: (Option<String>, Option<String>) = conn.query_row(
        "SELECT MIN(t), MAX(t) FROM (SELECT created_at t FROM screening_ai UNION ALL SELECT created_at FROM agent_steps
         UNION ALL SELECT created_at FROM review_drafts UNION ALL SELECT created_at FROM gap_deep_checks)",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    Ok(AiUsage {
        suggestions: n(conn, "SELECT COUNT(*) FROM screening_ai")?,
        suggest_include: n(conn, "SELECT COUNT(*) FROM screening_ai WHERE suggestion = 'include'")?,
        suggest_exclude: n(conn, "SELECT COUNT(*) FROM screening_ai WHERE suggestion = 'exclude'")?,
        suggest_unsure: n(conn, "SELECT COUNT(*) FROM screening_ai WHERE suggestion = 'unsure'")?,
        decided: n(conn, "SELECT COUNT(*) FROM screening_ai a JOIN screening s ON s.paper_id = a.paper_id WHERE a.suggestion <> 'unsure'")?,
        followed: n(conn, "SELECT COUNT(*) FROM screening_ai a JOIN screening s ON s.paper_id = a.paper_id WHERE a.suggestion = s.decision")?,
        matrix_ai_cells: n(conn, "SELECT COUNT(*) FROM paper_matrix WHERE source = 'ai'")?,
        matrix_user_cells: n(conn, "SELECT COUNT(*) FROM paper_matrix WHERE source = 'user'")?,
        vectors: n(conn, "SELECT COUNT(*) FROM paper_embeddings")?,
        drafts: n(conn, "SELECT COUNT(*) FROM review_drafts")?,
        deep_checks: n(conn, "SELECT COUNT(*) FROM gap_deep_checks")?,
        conflicts: n(conn, "SELECT COUNT(*) FROM topic_conflicts")?,
        agent_runs: n(conn, "SELECT COUNT(DISTINCT run_id) FROM agent_steps")?,
        agent_steps: n(conn, "SELECT COUNT(*) FROM agent_steps")?,
        agent_approved: n(conn, "SELECT COUNT(*) FROM agent_steps WHERE approved = 1")?,
        agent_declined: n(conn, "SELECT COUNT(*) FROM agent_steps WHERE approved = 0")?,
        agreement_unsure: a.unsure,
        agreement: a.result,
        models: models(conn)?,
        first_use: dates.0.map(|d| d.chars().take(10).collect()),
        last_use: dates.1.map(|d| d.chars().take(10).collect()),
    })
}
