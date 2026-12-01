//! OpenAI API: JSON answers from a chat model (screening suggestions, topic names) and
//! text embeddings (semantic topics). HTTPS to api.openai.com only, with timeouts and a
//! size cap on every reply. The key comes from the OS keychain and is sent as a
//! sensitive header, never logged.

use crate::error::{AppError, AppResult};
use crate::http;
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;

pub mod responses;

pub const SERVICE: &str = "OpenAI";
const CHAT_URL: &str = "https://api.openai.com/v1/chat/completions";
const EMBED_URL: &str = "https://api.openai.com/v1/embeddings";
/// Small, inexpensive models; screening and naming need judgement, not depth.
pub const CHAT_MODEL: &str = "gpt-5-mini";
pub const EMBED_MODEL: &str = "text-embedding-3-small";
/// Inputs per embedding request, and characters kept per input.
pub const EMBED_BATCH: usize = 100;
const EMBED_CHARS: usize = 6000;
const MAX_REPLY: usize = 8 * 1024 * 1024;

fn auth(key: &str) -> AppResult<reqwest::header::HeaderValue> {
    http::secret_header(&format!("Bearer {key}"))
}

/// How long the model reasons first: "minimal" for sorting and extracting, "low" for writing.
#[derive(Clone, Copy)]
pub enum Effort {
    Minimal,
    Low,
}

/// Asks the chat model for one JSON object matching `schema` (strict structured output).
pub async fn chat_json(client: &reqwest::Client, key: &str, system: &str, user: &str, name: &str, schema: Value, effort: Effort) -> AppResult<Value> {
    let body = json!({
        "model": CHAT_MODEL,
        "reasoning_effort": match effort { Effort::Minimal => "minimal", Effort::Low => "low" },
        "messages": [{ "role": "system", "content": system }, { "role": "user", "content": user }],
        "response_format": { "type": "json_schema", "json_schema": { "name": name, "strict": true, "schema": schema } },
    });
    let res = client.post(CHAT_URL).header("Authorization", auth(key)?).timeout(Duration::from_secs(180)).json(&body).send().await?;
    http::check(&res, SERVICE)?;
    let reply: Value = serde_json::from_slice(&http::body_limited(res, MAX_REPLY, SERVICE).await?).map_err(|_| bad_reply())?;
    let content = reply.pointer("/choices/0/message/content").and_then(Value::as_str).ok_or_else(bad_reply)?;
    serde_json::from_str(content).map_err(|_| bad_reply())
}

#[derive(Deserialize)]
struct EmbedReply {
    data: Vec<EmbedItem>,
}

#[derive(Deserialize)]
struct EmbedItem {
    index: usize,
    embedding: Vec<f32>,
}

/// One vector per input, in input order. At most `EMBED_BATCH` inputs per call.
pub async fn embed(client: &reqwest::Client, key: &str, inputs: &[String]) -> AppResult<Vec<Vec<f32>>> {
    if inputs.is_empty() || inputs.len() > EMBED_BATCH {
        return Err(AppError::Internal);
    }
    let texts: Vec<String> = inputs.iter().map(|t| t.chars().take(EMBED_CHARS).collect()).collect();
    let body = json!({ "model": EMBED_MODEL, "input": texts });
    let res = client.post(EMBED_URL).header("Authorization", auth(key)?).timeout(Duration::from_secs(90)).json(&body).send().await?;
    http::check(&res, SERVICE)?;
    let mut reply: EmbedReply = serde_json::from_slice(&http::body_limited(res, MAX_REPLY * 4, SERVICE).await?).map_err(|_| bad_reply())?;
    reply.data.sort_by_key(|d| d.index);
    if reply.data.len() != inputs.len() {
        return Err(bad_reply());
    }
    Ok(reply.data.into_iter().map(|d| d.embedding).collect())
}

fn bad_reply() -> AppError {
    AppError::Http(crate::tr!("balasan OpenAI tidak bisa dibaca", "the OpenAI reply could not be read").into())
}

/// Runs one chat request per item at most `PARALLEL` at a time, keeping input order.
/// Each task owns its data, so the requests can run on the async runtime together.
pub const PARALLEL: usize = 5;

pub async fn chat_many(client: &reqwest::Client, key: &str, system: &str, users: Vec<String>, name: &'static str, schema: Value) -> Vec<AppResult<Value>> {
    let mut out = Vec::with_capacity(users.len());
    for group in users.chunks(PARALLEL) {
        let tasks: Vec<_> = group.iter().map(|user| {
            let (client, key, system, user, schema) = (client.clone(), key.to_string(), system.to_string(), user.clone(), schema.clone());
            tauri::async_runtime::spawn(async move { chat_json(&client, &key, &system, &user, name, schema, Effort::Minimal).await })
        }).collect();
        for task in tasks {
            out.push(task.await.unwrap_or(Err(AppError::Internal)));
        }
    }
    out
}

/// The stored key, or a clear message that one is needed. Keychain access runs off the async workers.
pub async fn key() -> AppResult<String> {
    tauri::async_runtime::spawn_blocking(|| crate::secrets::get(crate::secrets::Service::Openai))
        .await
        .map_err(|_| AppError::Internal)??
        .ok_or_else(|| AppError::Invalid(crate::tr!("isi kunci API OpenAI dulu di Pengaturan", "add an OpenAI API key in Settings first").into()))
}
