//! Semantic topics: embeds titles and abstracts with OpenAI, groups them, and optionally
//! asks the chat model for a short name per topic.

use super::with_analysis;
use crate::analysis::{current_year, semantic::{self, SemanticTopics}};
use crate::db::embeddings;
use crate::error::{AppError, AppResult};
use crate::openai::{self, embed_model, EMBED_BATCH};
use crate::AppState;
use serde::Serialize;
use serde_json::{json, Value};
use tauri::State;

/// Documents embedded per run, ten requests.
const PER_RUN: i64 = 1000;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmbedRun {
    pub embedded: usize,
    pub remaining: i64,
    pub error: Option<String>,
}

#[derive(Serialize)]
pub struct TopicName {
    pub id: usize,
    pub name: String,
    pub summary: String,
}

fn checked_k(k: u32) -> AppResult<usize> {
    if k > 20 {
        return Err(AppError::Invalid(crate::tr!("jumlah topik paling banyak 20", "at most 20 topics").into()));
    }
    Ok(k as usize)
}

#[tauri::command(async)]
pub fn embeddings_pending(state: State<'_, AppState>) -> AppResult<i64> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    embeddings::remaining(&conn, embed_model())
}

/// Sends titles and abstracts still without a vector to OpenAI, up to 1,000 per run.
#[tauri::command]
pub async fn embed_documents(state: State<'_, AppState>) -> AppResult<EmbedRun> {
    let key = openai::key().await?;
    embed(state.inner(), &key).await
}

pub async fn embed(state: &AppState, key: &crate::ai::Ai) -> AppResult<EmbedRun> {
    let opening = state.opening();
    key.provider.embed_url()?;
    let todo = {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        embeddings::waiting(&conn, embed_model(), PER_RUN)?
    };
    let (mut embedded, mut error) = (0, None);
    for chunk in todo.chunks(EMBED_BATCH) {
        let texts: Vec<String> = chunk.iter().map(|c| c.1.clone()).collect();
        match openai::embed(&state.http, key, &texts).await {
            Ok(vectors) => {
                let items: Vec<(i64, Vec<f32>)> = chunk.iter().map(|c| c.0).zip(vectors).collect();
                let mut conn = state.db_of(opening)?;
                embeddings::save(&mut conn, embed_model(), &items)?;
                embedded += items.len();
            }
            Err(e) => {
                error = Some(e.to_string());
                break;
            }
        }
    }
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    Ok(EmbedRun { embedded, remaining: embeddings::remaining(&conn, embed_model())?, error })
}

/// Topics of the embedded documents the analyses use; `k` 0 picks the number itself.
#[tauri::command(async)]
pub fn semantic_topics(state: State<'_, AppState>, k: u32) -> AppResult<SemanticTopics> {
    let k = checked_k(k)?;
    with_analysis(&state, |conn| semantic::compute(conn, embeddings::load(conn, embed_model())?, k, current_year(conn)?))
}

/// A short name and one-sentence summary per topic, from its terms and typical titles.
#[tauri::command]
pub async fn name_semantic_topics(state: State<'_, AppState>, k: u32) -> AppResult<Vec<TopicName>> {
    let key = openai::key().await?;
    names(state.inner(), &key, k).await
}

pub async fn names(state: &AppState, key: &crate::ai::Ai, k: u32) -> AppResult<Vec<TopicName>> {
    let k = checked_k(k)?;
    let topics = with_analysis(state, |conn| semantic::compute(conn, embeddings::load(conn, embed_model())?, k, current_year(conn)?))?.topics;
    if topics.is_empty() {
        return Ok(Vec::new());
    }
    let lang = if crate::lang::english() { "English" } else { "formal academic Indonesian (bahasa Indonesia baku), in plain professional wording" };
    let list: Vec<Value> = topics.iter().map(|t| json!({ "id": t.id, "terms": t.terms, "titles": t.samples.iter().map(|s| &s.title).collect::<Vec<_>>() })).collect();
    let schema = json!({
        "type": "object", "additionalProperties": false, "required": ["topics"],
        "properties": { "topics": { "type": "array", "items": {
            "type": "object", "additionalProperties": false, "required": ["id", "name", "summary"],
            "properties": { "id": { "type": "integer" }, "name": { "type": "string" }, "summary": { "type": "string" } }
        }}}
    });
    let system = format!("You name research topics found by clustering paper abstracts. For each topic give a name of 2 to 6 words and a summary of at most 20 words, both in {lang}, based only on the given terms and titles.");
    let reply = openai::chat_json(&state.http, key, &system, &Value::Array(list).to_string(), "topics", schema, openai::Effort::Minimal).await?;
    let clip = |v: &Value, n: usize| v.as_str().map(|s| s.chars().filter(|c| !c.is_control()).take(n).collect::<String>());
    Ok(reply["topics"].as_array().into_iter().flatten().filter_map(|t| {
        let id = t["id"].as_u64()? as usize;
        (id < topics.len()).then_some(TopicName { id, name: clip(&t["name"], 80)?, summary: clip(&t["summary"], 200)? })
    }).collect())
}
