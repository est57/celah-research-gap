//! AI screening suggestions from OpenAI. Titles and abstracts of unscreened documents go
//! to the chat model with the researcher's criteria; the reply is checked and stored as
//! advice next to each document. Nothing here changes a screening decision.

use crate::db::ai_screening::{self, MAX_REASON};
use crate::error::{AppError, AppResult};
use crate::openai;
use crate::AppState;
use serde::Serialize;
use serde_json::{json, Value};
use tauri::State;

/// Documents per request, and per run (so one click costs a known, small amount).
const BATCH: i64 = 10;
const PER_RUN: i64 = 50;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiRun {
    pub suggested: usize,
    pub remaining: i64,
    pub error: Option<String>,
}

#[tauri::command(async)]
pub fn screening_criteria(state: State<'_, AppState>) -> AppResult<(String, i64)> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    Ok((ai_screening::criteria(&conn)?, ai_screening::remaining(&conn)?))
}

/// Saves the criteria without asking the AI, e.g. to send them to a second researcher.
#[tauri::command(async)]
pub fn save_screening_criteria(state: State<'_, AppState>, criteria: String) -> AppResult<(String, i64)> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    Ok((ai_screening::set_criteria(&conn, &criteria)?, ai_screening::remaining(&conn)?))
}

fn schema() -> Value {
    json!({
        "type": "object", "additionalProperties": false, "required": ["items"],
        "properties": { "items": { "type": "array", "items": {
            "type": "object", "additionalProperties": false, "required": ["id", "decision", "reason"],
            "properties": {
                "id": { "type": "integer" },
                "decision": { "type": "string", "enum": ai_screening::SUGGESTIONS },
                "reason": { "type": "string" }
            }
        }}}
    })
}

/// Saves the criteria, then asks for suggestions on up to 50 unscreened documents.
#[tauri::command]
pub async fn ai_screen_suggest(state: State<'_, AppState>, criteria: String) -> AppResult<AiRun> {
    let key = openai::key().await?;
    suggest(state.inner(), &key, &criteria).await
}

pub async fn suggest(state: &AppState, key: &crate::ai::Ai, criteria: &str) -> AppResult<AiRun> {
    let opening = state.opening();
    let (criteria, todo) = {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        let c = ai_screening::set_criteria(&conn, criteria)?;
        (c, ai_screening::waiting(&conn, PER_RUN)?)
    };
    let lang = if crate::lang::english() { "English" } else { "formal academic Indonesian (bahasa Indonesia baku), in plain professional wording" };
    let system = format!(
        "You screen titles and abstracts for a systematic literature review. Apply the inclusion criteria strictly. \
         Answer include, exclude, or unsure when the abstract is missing or the criteria cannot be judged. \
         Give a reason of at most 25 words in {lang}. Return one item per document, using its id."
    );
    let chunks: Vec<&[(i64, String, String)]> = todo.chunks(BATCH as usize).collect();
    let users: Vec<String> = chunks.iter().map(|chunk| {
        let docs: Vec<Value> = chunk.iter().map(|(id, title, abs)| json!({ "id": id, "title": title, "abstract": abs })).collect();
        format!("Inclusion criteria:\n{criteria}\n\nDocuments (JSON):\n{}", Value::Array(docs))
    }).collect();
    let replies = openai::chat_many(&state.http, key, &system, users, "screening", schema()).await;
    let (mut suggested, mut error) = (0, None);
    // A failed batch is not marked, so the next run asks for it again.
    for (chunk, reply) in chunks.into_iter().zip(replies) {
        let reply = match reply {
            Ok(r) => r,
            Err(e) => {
                error.get_or_insert(e.to_string());
                continue;
            }
        };
        let items: Vec<(i64, String, String)> = reply["items"].as_array().into_iter().flatten().filter_map(|it| {
            Some((it["id"].as_i64()?, it["decision"].as_str()?.to_string(), it["reason"].as_str()?.chars().take(MAX_REASON).collect()))
        }).collect();
        let asked: Vec<i64> = chunk.iter().map(|c| c.0).collect();
        let mut conn = state.db_of(opening)?;
        suggested += ai_screening::save(&mut conn, key.provider.chat_model(), &asked, &items)?;
    }
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    Ok(AiRun { suggested, remaining: ai_screening::remaining(&conn)?, error })
}
