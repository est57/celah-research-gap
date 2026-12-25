//! Chat models (JSON answers: screening suggestions, topic names, drafts) and text
//! embeddings (semantic topics) over the OpenAI-compatible API of the chosen provider.
//! HTTPS to the provider's own host only, with timeouts and a size cap on every reply.
//! The key comes from the OS keychain and is sent as a sensitive header, never logged.

use crate::ai::Ai;
use crate::error::{AppError, AppResult};
use crate::http;
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;

pub mod chat_tools;
pub mod responses;

pub use crate::ai::ai as key;

/// Inputs per embedding request, and characters kept per input.
pub const EMBED_BATCH: usize = 100;
const EMBED_CHARS: usize = 6000;
const MAX_REPLY: usize = 8 * 1024 * 1024;

/// The embedding model of the chosen provider; vectors are stored per model.
pub fn embed_model() -> &'static str {
    crate::ai::current().embed_model()
}

pub(crate) fn auth(key: &str) -> AppResult<reqwest::header::HeaderValue> {
    http::secret_header(&format!("Bearer {key}"))
}

/// How long the model reasons first: the least possible for sorting and extracting, "low" for writing.
#[derive(Clone, Copy)]
pub enum Effort {
    Minimal,
    Low,
}

/// Asks the chat model for one JSON object matching `schema`. Providers without strict
/// schemas get the schema in the instructions; a blank or unreadable reply is asked once more.
pub async fn chat_json(client: &reqwest::Client, ai: &Ai, system: &str, user: &str, name: &str, schema: Value, effort: Effort) -> AppResult<Value> {
    let p = ai.provider;
    let mut body = json!({
        "model": p.chat_model(),
        "reasoning_effort": match effort { Effort::Minimal => p.least_effort(), Effort::Low => "low" },
    });
    if p.strict_json() {
        body["messages"] = json!([{ "role": "system", "content": system }, { "role": "user", "content": user }]);
        body["response_format"] = json!({ "type": "json_schema", "json_schema": { "name": name, "strict": true, "schema": schema } });
    } else {
        let system = format!("{system}\n\nReply with one json object only, valid against this JSON Schema (every listed property present, no others):\n{schema}");
        body["messages"] = json!([{ "role": "system", "content": system }, { "role": "user", "content": user }]);
        body["response_format"] = json!({ "type": "json_object" });
        body["max_tokens"] = json!(16384);
    }
    for _ in 0..2 {
        let res = client.post(p.chat_url()).header("Authorization", auth(&ai.key)?).timeout(Duration::from_secs(180)).json(&body).send().await?;
        check(&res, ai, p.chat_model())?;
        let reply: Value = serde_json::from_slice(&http::body_limited(res, MAX_REPLY, p.label()).await?).map_err(|_| bad_reply(ai))?;
        let content = reply.pointer("/choices/0/message/content").and_then(Value::as_str).unwrap_or("");
        if let Ok(v @ Value::Object(_)) = serde_json::from_str::<Value>(strip_fence(content)) {
            return Ok(v);
        }
    }
    Err(bad_reply(ai))
}

/// Some models wrap JSON in a Markdown code fence; the object inside is what counts.
fn strip_fence(s: &str) -> &str {
    let t = s.trim();
    let t = t.strip_prefix("```json").or_else(|| t.strip_prefix("```")).unwrap_or(t);
    t.strip_suffix("```").unwrap_or(t).trim()
}

#[derive(Deserialize)]
struct EmbedReply {
    data: Vec<EmbedItem>,
}

#[derive(Deserialize)]
struct EmbedItem {
    /// Missing on some providers; the stable sort then keeps the reply order.
    #[serde(default)]
    index: usize,
    embedding: Vec<f32>,
}

/// One vector per input, in input order. At most `EMBED_BATCH` inputs per call.
pub async fn embed(client: &reqwest::Client, ai: &Ai, inputs: &[String]) -> AppResult<Vec<Vec<f32>>> {
    if inputs.is_empty() || inputs.len() > EMBED_BATCH {
        return Err(AppError::Internal);
    }
    let p = ai.provider;
    let texts: Vec<String> = inputs.iter().map(|t| t.chars().take(EMBED_CHARS).collect()).collect();
    let body = json!({ "model": p.embed_model(), "input": texts });
    let res = client.post(p.embed_url()?).header("Authorization", auth(&ai.key)?).timeout(Duration::from_secs(90)).json(&body).send().await?;
    check(&res, ai, p.embed_model())?;
    let mut reply: EmbedReply = serde_json::from_slice(&http::body_limited(res, MAX_REPLY * 4, p.label()).await?).map_err(|_| bad_reply(ai))?;
    reply.data.sort_by_key(|d| d.index);
    if reply.data.len() != inputs.len() {
        return Err(bad_reply(ai));
    }
    Ok(reply.data.into_iter().map(|d| d.embedding).collect())
}

/// Providers retire models and then answer 404; that calls for a newer Celah, not a retry.
pub(crate) fn check(res: &reqwest::Response, ai: &Ai, model: &str) -> AppResult<()> {
    if res.status() != reqwest::StatusCode::NOT_FOUND {
        return http::check(res, ai.provider.label());
    }
    let l = ai.provider.label();
    Err(AppError::Http(crate::tr!(
        format!("model {model} tidak tersedia untuk kunci API {l} Anda; perbarui Celah atau pilih penyedia AI lain di Pengaturan"),
        format!("the model {model} is not available to your {l} API key; update Celah or choose another AI provider in Settings")
    )))
}

pub(crate) fn bad_reply(ai: &Ai) -> AppError {
    let l = ai.provider.label();
    AppError::Http(crate::tr!(format!("balasan {l} tidak bisa dibaca"), format!("the {l} reply could not be read")))
}

/// Runs one chat request per item at most `PARALLEL` at a time, keeping input order.
/// Each task owns its data, so the requests can run on the async runtime together.
pub const PARALLEL: usize = 5;

pub async fn chat_many(client: &reqwest::Client, ai: &Ai, system: &str, users: Vec<String>, name: &'static str, schema: Value) -> Vec<AppResult<Value>> {
    let mut out = Vec::with_capacity(users.len());
    for group in users.chunks(PARALLEL) {
        let tasks: Vec<_> = group.iter().map(|user| {
            let (client, ai, system, user, schema) = (client.clone(), ai.clone(), system.to_string(), user.clone(), schema.clone());
            tauri::async_runtime::spawn(async move { chat_json(&client, &ai, &system, &user, name, schema, Effort::Minimal).await })
        }).collect();
        for task in tasks {
            out.push(task.await.unwrap_or(Err(AppError::Internal)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn fences_are_stripped() {
        assert_eq!(super::strip_fence("```json\n{\"a\":1}\n```"), "{\"a\":1}");
        assert_eq!(super::strip_fence(" {\"a\":1} "), "{\"a\":1}");
    }
}
