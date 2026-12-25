//! Fills the literature matrix with OpenAI: each abstract is read for aim, method, data,
//! result and limitation. Only what the abstract states is asked for; empty is allowed.

use super::ai_screen::AiRun;
use crate::db::matrix_ai;
use crate::error::{AppError, AppResult};
use crate::openai;
use crate::AppState;
use serde_json::{json, Value};
use tauri::State;

const BATCH: usize = 5;
const PER_RUN: i64 = 30;
const FIELDS: [&str; 5] = ["aim", "method", "data", "result", "limitation"];

#[tauri::command(async)]
pub fn matrix_ai_pending(state: State<'_, AppState>) -> AppResult<i64> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    matrix_ai::remaining(&conn)
}

fn schema() -> Value {
    let cell = json!({ "type": "string" });
    let props: serde_json::Map<String, Value> = std::iter::once(("id".to_string(), json!({ "type": "integer" })))
        .chain(FIELDS.iter().map(|f| (f.to_string(), cell.clone())))
        .collect();
    let mut required = vec!["id"];
    required.extend(FIELDS);
    json!({
        "type": "object", "additionalProperties": false, "required": ["items"],
        "properties": { "items": { "type": "array", "items": {
            "type": "object", "additionalProperties": false, "required": required, "properties": props
        }}}
    })
}

/// Sends up to 30 abstracts (most cited first) and stores the extracted cells.
#[tauri::command]
pub async fn ai_fill_matrix(state: State<'_, AppState>) -> AppResult<AiRun> {
    let key = openai::key().await?;
    fill(state.inner(), &key).await
}

pub async fn fill(state: &AppState, key: &crate::ai::Ai) -> AppResult<AiRun> {
    let opening = state.opening();
    let todo = {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        matrix_ai::waiting(&conn, PER_RUN)?
    };
    let lang = if crate::lang::english() { "English" } else { "formal academic Indonesian (bahasa Indonesia baku), in plain professional wording" };
    let system = format!(
        "You extract a literature matrix from abstracts. For each document give its aim, method, data (dataset, sample, setting), \
         main result (with numbers when stated) and limitation, each at most 35 words in {lang}. Use only what the abstract states; \
         leave a field empty when the abstract does not say it. Keep technical terms in English."
    );
    let chunks: Vec<&[(i64, String, String)]> = todo.chunks(BATCH).collect();
    let users: Vec<String> = chunks.iter().map(|chunk| {
        Value::Array(chunk.iter().map(|(id, title, abs)| json!({ "id": id, "title": title, "abstract": abs })).collect()).to_string()
    }).collect();
    let replies = openai::chat_many(&state.http, key, &system, users, "matrix", schema()).await;
    let (mut suggested, mut error) = (0, None);
    // A failed batch is not marked, so the next run sends it again.
    for (chunk, reply) in chunks.into_iter().zip(replies) {
        let reply = match reply {
            Ok(r) => r,
            Err(e) => {
                error.get_or_insert(e.to_string());
                continue;
            }
        };
        let items: Vec<(i64, [String; 5])> = reply["items"].as_array().into_iter().flatten().filter_map(|it| {
            let cell = |f: &str| it[f].as_str().unwrap_or("").to_string();
            Some((it["id"].as_i64()?, FIELDS.map(cell)))
        }).collect();
        let asked: Vec<i64> = chunk.iter().map(|c| c.0).collect();
        let mut conn = state.db_of(opening)?;
        suggested += matrix_ai::save(&mut conn, &asked, &items, key.provider.chat_model())?;
    }
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    Ok(AiRun { suggested, remaining: matrix_ai::remaining(&conn)?, error })
}
