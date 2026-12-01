//! OpenAI Responses API with function tools, used by the research agent. Nothing is stored
//! on OpenAI's side (store: false); reasoning comes back encrypted so the conversation can
//! continue from the items the agent keeps locally.

use super::SERVICE;
use crate::error::{AppError, AppResult};
use crate::http;
use serde_json::{json, Value};
use std::time::Duration;

const URL: &str = "https://api.openai.com/v1/responses";
/// The model the agent plans with; checked to support function tools on this endpoint.
pub const AGENT_MODEL: &str = "gpt-6.2-astra";
const MAX_REPLY: usize = 4 * 1024 * 1024;

/// One model turn: the output items (reasoning, messages, function calls) in order.
pub async fn respond(client: &reqwest::Client, key: &str, instructions: &str, input: &[Value], tools: &Value) -> AppResult<Vec<Value>> {
    let body = json!({
        "model": AGENT_MODEL,
        "instructions": instructions,
        "input": input,
        "tools": tools,
        "reasoning": { "effort": "medium" },
        "include": ["reasoning.encrypted_content"],
        "store": false,
    });
    let auth = http::secret_header(&format!("Bearer {key}"))?;
    let res = client.post(URL).header("Authorization", auth).timeout(Duration::from_secs(240)).json(&body).send().await?;
    http::check(&res, SERVICE)?;
    let reply: Value = serde_json::from_slice(&http::body_limited(res, MAX_REPLY, SERVICE).await?)
        .map_err(|_| AppError::Http(crate::tr!("balasan OpenAI tidak bisa dibaca", "the OpenAI reply could not be read").into()))?;
    Ok(reply["output"].as_array().cloned().unwrap_or_default())
}

/// The text of the message items in an output, joined.
pub fn text_of(output: &[Value]) -> String {
    output.iter().filter(|o| o["type"] == "message")
        .flat_map(|o| o["content"].as_array().cloned().unwrap_or_default())
        .filter_map(|c| c["text"].as_str().map(str::to_string))
        .collect::<Vec<_>>().join("\n")
}
