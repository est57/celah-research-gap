//! Literature-review draft for one semantic topic: OpenAI writes a synthesis from the
//! topic's most typical abstracts; citations are resolved against the collection.

use super::with_analysis;
use crate::analysis::review_draft::{load, resolve, Cited};
use crate::analysis::{current_year, semantic};
use crate::db::{embeddings, review_drafts};
use crate::error::{AppError, AppResult};
use crate::openai::{self, embed_model};
use crate::AppState;
use serde::Serialize;
use serde_json::{json, Value};
use tauri::State;

/// Documents given to the model per topic, most typical first.
const SOURCES: usize = 12;

#[derive(Serialize)]
pub struct ReviewDraft {
    pub paragraphs: Vec<String>,
    /// Reference list of the cited documents, alphabetical.
    pub references: Vec<String>,
}

/// (citation, title, abstract) of the topic's most typical documents.
fn sources(conn: &rusqlite::Connection, ids: &[i64]) -> Vec<(Cited, String, String)> {
    ids.iter().filter_map(|&id| load(conn, id).ok()).collect()
}

/// Writes the draft and keeps it under `title` (the topic's name) for the chapter export.
#[tauri::command]
pub async fn topic_review_draft(state: State<'_, AppState>, k: u32, topic: u32, title: String) -> AppResult<ReviewDraft> {
    let opening = state.opening();
    let key = openai::key().await?;
    let d = draft(state.inner(), &key, k, topic).await?;
    let conn = state.db_of(opening)?;
    review_drafts::save(&conn, &title, &d.paragraphs, &d.references, key.provider.chat_model())?;
    Ok(d)
}

#[tauri::command(async)]
pub fn list_review_drafts(state: State<'_, AppState>) -> AppResult<Vec<review_drafts::SavedDraft>> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    review_drafts::list(&conn)
}

#[tauri::command(async)]
pub fn delete_review_draft(state: State<'_, AppState>, id: i64) -> AppResult<bool> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    review_drafts::delete(&conn, id)
}

pub async fn draft(state: &AppState, key: &crate::ai::Ai, k: u32, topic: u32) -> AppResult<ReviewDraft> {
    if k > 20 || topic > 20 {
        return Err(AppError::Invalid(crate::tr!("topik tidak dikenal", "unknown topic").into()));
    }
    let docs = with_analysis(state, |conn| {
        let topics = semantic::compute(conn, embeddings::load(conn, embed_model())?, k as usize, current_year(conn)?)?.topics;
        let t = topics.get(topic as usize).ok_or_else(|| AppError::Invalid(crate::tr!("topik tidak dikenal", "unknown topic").into()))?;
        Ok(sources(conn, &t.members.iter().take(SOURCES).copied().collect::<Vec<_>>()))
    })?;
    if docs.is_empty() {
        return Err(AppError::Invalid(crate::tr!("topik ini belum punya dokumen", "this topic has no documents yet").into()));
    }
    let lang = if crate::lang::english() { "English" } else { "formal academic Indonesian (bahasa Indonesia baku), in plain professional wording" };
    let system = format!(
        "You write part of the literature review chapter of a thesis, in {lang}. From the numbered documents, write 2 to 4 paragraphs \
         that synthesise them: group shared approaches, compare methods and findings, note disagreements, and end with what remains \
         unstudied. Cite with the document numbers in square brackets, e.g. [2] or [1, 4]. Use only facts stated in the given abstracts; \
         never cite anything else and never write author names or years yourself."
    );
    let list: Vec<Value> = docs.iter().enumerate().map(|(i, (_, title, abs))| json!({ "n": i + 1, "title": title, "abstract": abs })).collect();
    let schema = json!({
        "type": "object", "additionalProperties": false, "required": ["paragraphs"],
        "properties": { "paragraphs": { "type": "array", "items": { "type": "string" } } }
    });
    let reply = openai::chat_json(&state.http, key, &system, &Value::Array(list).to_string(), "review", schema, openai::Effort::Low).await?;
    let cited: Vec<Cited> = docs.into_iter().map(|d| d.0).collect();
    let mut used: Vec<usize> = Vec::new();
    let paragraphs: Vec<String> = reply["paragraphs"].as_array().into_iter().flatten().filter_map(Value::as_str).take(6).map(|p| {
        let clean: String = p.chars().filter(|c| !c.is_control()).take(3000).collect();
        let (text, nums) = resolve(&clean, &cited);
        used.extend(nums.into_iter().filter(|n| !used.contains(n)).collect::<Vec<_>>());
        text
    }).collect();
    let mut references: Vec<String> = used.iter().map(|&n| cited[n - 1].full.clone()).collect();
    references.sort_by_key(|r| r.to_lowercase());
    Ok(ReviewDraft { paragraphs, references })
}
