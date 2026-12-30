//! How AI was used in this project, counted from what is stored, so it can be reported
//! honestly in a thesis or paper: suggestions made and followed, cells and drafts written,
//! agent steps approved, and the blind agreement check.

use super::ai_models::{self, ModelsByUse};
use super::agreement;
use crate::analysis::kappa::Agreement;
use crate::error::AppResult;
use rusqlite::Connection;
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
    /// Part of `matrix_ai_cells`: filled from the full text, each with a quote and page.
    pub matrix_pdf_cells: i64,
    pub matrix_user_cells: i64,
    pub pdf_reads: i64,
    /// Documents AI sorted into the evidence map, counted once per aspect.
    pub evidence_reads: i64,
    /// Those whose answer had no quote in the text, so it was not used.
    pub evidence_rejected: i64,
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
    /// Models per kind of result, and all of them once, as stored with the results.
    pub models: ModelsByUse,
    pub used_models: Vec<String>,
    /// Some results were made before Celah stored the model name.
    pub models_unrecorded: bool,
    pub first_use: Option<String>,
    pub last_use: Option<String>,
}

fn n(conn: &Connection, sql: &str) -> AppResult<i64> {
    Ok(conn.query_row(sql, [], |r| r.get(0))?)
}

pub fn usage(conn: &Connection) -> AppResult<AiUsage> {
    let a = agreement::state(conn)?;
    let models = ai_models::by_use(conn)?;
    let used = models.all();
    let dates: (Option<String>, Option<String>) = conn.query_row(
        "SELECT MIN(t), MAX(t) FROM (SELECT created_at t FROM screening_ai UNION ALL SELECT created_at FROM agent_steps
         UNION ALL SELECT updated_at FROM paper_matrix WHERE source = 'ai' UNION ALL SELECT created_at FROM topic_conflicts
         UNION ALL SELECT created_at FROM review_drafts UNION ALL SELECT created_at FROM gap_deep_checks
         UNION ALL SELECT created_at FROM facet_ai UNION ALL SELECT ai_read_at FROM paper_pdfs WHERE ai_read_at IS NOT NULL)",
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
        matrix_pdf_cells: n(conn, "SELECT COUNT(*) FROM paper_matrix m JOIN pdf_ai_cells c ON c.paper_id = m.paper_id AND c.col = m.col AND c.text = m.text WHERE m.source = 'ai'")?,
        pdf_reads: n(conn, "SELECT COUNT(*) FROM paper_pdfs WHERE ai_model IS NOT NULL")?,
        matrix_user_cells: n(conn, "SELECT COUNT(*) FROM paper_matrix WHERE source = 'user'")?,
        evidence_reads: n(conn, "SELECT COUNT(*) FROM facet_ai")?,
        evidence_rejected: n(conn, "SELECT COUNT(*) FROM facet_ai WHERE outcome = 'rejected'")?,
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
        models,
        used_models: used.names,
        models_unrecorded: used.unrecorded,
        first_use: dates.0.map(|d| d.chars().take(10).collect()),
        last_use: dates.1.map(|d| d.chars().take(10).collect()),
    })
}
