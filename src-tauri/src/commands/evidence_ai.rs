//! Completes the evidence map with the chosen AI provider. Nothing is sent before the window
//! has shown what goes where, and only the documents shown there are sent.

use super::with_analysis;
use crate::ai::{self, Ai, Provider};
use crate::analysis::evidence_map::ai::{self as reader, Plan};
use crate::db::facets::{self, Outcome};
use crate::error::{AppError, AppResult};
use crate::{ai_cost, openai, tr, AppState};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::State;

const BATCH: usize = 5;
const PER_RUN: usize = 30;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub provider: Provider,
    pub label: &'static str,
    /// Documents this run would send, and all that wait including them.
    pub papers: Vec<i64>,
    pub waiting: usize,
    pub without_abstract: usize,
    pub words: usize,
    /// Rough cost in US dollars.
    pub cost_usd: f64,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Outcomes {
    /// Documents with an answer.
    pub read: usize,
    /// Readings (document and aspect) with a category, outside the categories, not stated,
    /// and refused because their quote is not in the text.
    pub listed: usize,
    pub other: usize,
    pub none: usize,
    pub rejected: usize,
    pub waiting: usize,
    pub error: Option<String>,
}

/// What a run on this table would send, and to whom. Sends nothing.
#[tauri::command]
pub async fn evidence_ai_preview(state: State<'_, AppState>, row: i64, col: i64, within: Option<i64>) -> AppResult<Preview> {
    let provider = ai::ai().await?.provider;
    preview(with_analysis(&state, |conn| reader::plan(conn, row, col, within))?, provider)
}

fn preview(plan: Plan, provider: Provider) -> AppResult<Preview> {
    let docs = &plan.docs[..plan.docs.len().min(PER_RUN)];
    let fixed = reader::system(&plan.axes).chars().count() + reader::schema().to_string().len();
    let sent: usize = docs.chunks(BATCH).map(|c| fixed + reader::batch(c).chars().count()).sum();
    Ok(Preview {
        provider,
        label: provider.label(),
        papers: docs.iter().map(|d| d.paper).collect(),
        waiting: plan.docs.len(),
        without_abstract: plan.without_abstract,
        words: docs.iter().map(|d| d.title.split_whitespace().count() + d.abstract_text.split_whitespace().count()).sum(),
        cost_usd: ai_cost::sorting(provider, sent, docs.len()),
    })
}

/// One run at a time: a second one would send, and bill, the same documents again.
static RUNNING: AtomicBool = AtomicBool::new(false);

struct Run;

impl Run {
    fn start() -> AppResult<Self> {
        if RUNNING.swap(true, Ordering::SeqCst) {
            return facets::invalid(tr!("AI masih membaca dokumen; tunggu sampai selesai", "AI is still reading documents; wait until it is done"));
        }
        Ok(Self)
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        RUNNING.store(false, Ordering::SeqCst);
    }
}

/// Sends the previewed `papers` that are still unread to `provider`, the one shown in the
/// preview, and stores the answers.
#[tauri::command]
pub async fn evidence_ai_fill(state: State<'_, AppState>, row: i64, col: i64, within: Option<i64>, papers: Vec<i64>, provider: Provider) -> AppResult<Outcomes> {
    let ai = ai::ai().await?;
    if ai.provider != provider {
        return facets::invalid(tr!("penyedia AI telah diganti; ulangi langkah ini", "the AI provider was changed; start again"));
    }
    fill(state.inner(), &ai, (row, col, within), &papers).await
}

pub async fn fill(state: &AppState, ai: &Ai, (row, col, within): (i64, i64, Option<i64>), papers: &[i64]) -> AppResult<Outcomes> {
    if papers.is_empty() || papers.len() > PER_RUN {
        return facets::invalid(tr!("daftar dokumen tidak sah", "invalid list of documents"));
    }
    let _run = Run::start()?;
    let opening = state.opening();
    let mut plan = with_analysis(state, |conn| reader::plan(conn, row, col, within))?;
    plan.docs.retain(|d| papers.contains(&d.paper));
    let chunks: Vec<_> = plan.docs.chunks(BATCH).collect();
    let users = chunks.iter().map(|c| reader::batch(c)).collect();
    let replies = openai::chat_many(&state.http, ai, &reader::system(&plan.axes), users, "evidence_map", reader::schema()).await;

    let mut out = Outcomes { read: 0, listed: 0, other: 0, none: 0, rejected: 0, waiting: 0, error: None };
    {
        let mut conn = state.db_of(opening)?;
        // The answers name the categories as they were sent.
        let now = facets::axes(&conn)?;
        if !plan.axes.iter().all(|a| now.iter().any(|n| (n.id, &n.name, &n.values) == (a.id, &a.name, &a.values))) {
            return facets::invalid(tr!("kategori berubah selama AI membaca; hasilnya tidak disimpan", "the categories changed while AI was reading; nothing was saved"));
        }
        let tx = conn.transaction()?;
        // A failed request stores nothing, so the next run sends its documents again.
        for (chunk, reply) in chunks.iter().zip(replies) {
            let reply = match reply {
                Ok(r) => r,
                Err(e) => { out.error.get_or_insert(e.to_string()); continue; }
            };
            let answers = reader::parse(&reply, chunk, &plan.axes);
            out.read += chunk.iter().filter(|d| answers.iter().any(|a| a.0 == d.paper)).count();
            for (paper, axis, answer) in &answers {
                facets::save_ai(&tx, *paper, *axis, answer, ai.provider.chat_model())?;
                match answer.outcome {
                    Outcome::Listed => out.listed += 1,
                    Outcome::Other => out.other += 1,
                    Outcome::None => out.none += 1,
                    Outcome::Rejected => out.rejected += 1,
                }
            }
        }
        tx.commit()?;
    }
    out.waiting = with_analysis(state, |conn| reader::plan(conn, row, col, within))?.docs.len();
    Ok(out)
}

/// Removes every AI answer on these aspects. Entries of the researcher stay.
#[tauri::command(async)]
pub fn clear_evidence_ai(state: State<'_, AppState>, axes: Vec<i64>) -> AppResult<usize> {
    let mut conn = state.db.lock().map_err(|_| AppError::Internal)?;
    facets::clear_ai(&mut conn, &axes)
}
