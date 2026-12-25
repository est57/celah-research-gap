//! OpenAI Responses API with function tools, used by the research agent. Nothing is stored
//! on OpenAI's side (store: false); reasoning comes back encrypted so the conversation can
//! continue from the items the agent keeps locally.

use crate::ai::Ai;
use crate::error::AppResult;
use crate::http;
use serde_json::{json, Value};
use std::time::Duration;

const URL: &str = "https://api.openai.com/v1/responses";
const MAX_REPLY: usize = 4 * 1024 * 1024;

/// One model turn: the output items (reasoning, messages, function calls) in order.
pub async fn respond(client: &reqwest::Client, ai: &Ai, instructions: &str, input: &[Value], tools: &Value) -> AppResult<Vec<Value>> {
    let body = json!({
        "model": ai.provider.agent_model(),
        "instructions": instructions,
        "input": input,
        "tools": tools,
        "reasoning": { "effort": "medium" },
        "include": ["reasoning.encrypted_content"],
        "store": false,
    });
    let res = client.post(URL).header("Authorization", super::auth(&ai.key)?).timeout(Duration::from_secs(240)).json(&body).send().await?;
    super::check(&res, ai, ai.provider.agent_model())?;
    let reply: Value = serde_json::from_slice(&http::body_limited(res, MAX_REPLY, "OpenAI").await?).map_err(|_| super::bad_reply(ai))?;
    Ok(reply["output"].as_array().cloned().unwrap_or_default())
}

/// The text of the message items in an output, joined.
pub fn text_of(output: &[Value]) -> String {
    output.iter().filter(|o| o["type"] == "message")
        .flat_map(|o| o["content"].as_array().cloned().unwrap_or_default())
        .filter_map(|c| c["text"].as_str().map(str::to_string))
        .collect::<Vec<_>>().join("\n")
}
