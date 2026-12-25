//! One research-agent turn for any provider. OpenAI uses the Responses API; the others use
//! chat completions with tools. The conversation is kept in the Responses item format either
//! way, so this module converts it to chat messages and the reply back to items. Gemini's
//! thought signatures ride along in `extra_content` and are sent back unchanged.

use crate::ai::{Ai, Provider};
use crate::error::AppResult;
use crate::http;
use serde_json::{json, Value};
use std::time::Duration;

const MAX_REPLY: usize = 4 * 1024 * 1024;

/// One model turn: message and function-call items, in order.
pub async fn turn(client: &reqwest::Client, ai: &Ai, instructions: &str, input: &[Value], tools: &Value) -> AppResult<Vec<Value>> {
    if ai.provider == Provider::Openai {
        return super::responses::respond(client, ai, instructions, input, tools).await;
    }
    let p = ai.provider;
    let body = json!({
        "model": p.agent_model(),
        "reasoning_effort": "medium",
        "messages": messages(instructions, input),
        "tools": chat_tools(tools),
        "tool_choice": "auto",
    });
    let res = client.post(p.chat_url()).header("Authorization", super::auth(&ai.key)?).timeout(Duration::from_secs(240)).json(&body).send().await?;
    super::check(&res, ai, p.agent_model())?;
    let reply: Value = serde_json::from_slice(&http::body_limited(res, MAX_REPLY, p.label()).await?).map_err(|_| super::bad_reply(ai))?;
    let message = reply.pointer("/choices/0/message").ok_or_else(|| super::bad_reply(ai))?;
    Ok(items(message))
}

/// Responses-format tools to chat-format tools. `additionalProperties` and `strict` are left
/// out, since not every provider accepts them in a function declaration.
fn chat_tools(tools: &Value) -> Value {
    Value::Array(tools.as_array().into_iter().flatten().map(|t| {
        let mut params = t["parameters"].clone();
        if let Some(o) = params.as_object_mut() { o.remove("additionalProperties"); }
        json!({ "type": "function", "function": { "name": t["name"], "description": t["description"], "parameters": params } })
    }).collect())
}

/// Conversation items to chat messages. Consecutive function calls become one assistant
/// message with several tool calls; reasoning items (OpenAI only) are skipped.
fn messages(instructions: &str, input: &[Value]) -> Vec<Value> {
    let mut out = vec![json!({ "role": "system", "content": instructions })];
    for item in input {
        match item["type"].as_str() {
            Some("function_call") => {
                let mut call = json!({ "id": item["call_id"], "type": "function", "function": { "name": item["name"], "arguments": item["arguments"] } });
                if !item["extra_content"].is_null() { call["extra_content"] = item["extra_content"].clone(); }
                match out.last_mut().filter(|m| m["role"] == "assistant") {
                    Some(m) if m["tool_calls"].is_array() => { if let Some(a) = m["tool_calls"].as_array_mut() { a.push(call); } carry(m, item); }
                    Some(m) => { m["tool_calls"] = json!([call]); carry(m, item); }
                    None => {
                        let mut m = json!({ "role": "assistant", "content": null, "tool_calls": [call] });
                        carry(&mut m, item);
                        out.push(m);
                    }
                }
            }
            Some("function_call_output") => out.push(json!({ "role": "tool", "tool_call_id": item["call_id"], "content": item["output"] })),
            Some("message") => {
                let mut m = json!({ "role": "assistant", "content": super::responses::text_of(std::slice::from_ref(item)) });
                if !item["extra_content"].is_null() { m["extra_content"] = item["extra_content"].clone(); }
                carry(&mut m, item);
                out.push(m);
            }
            Some(_) => {}
            None if item["role"] == "user" => out.push(json!({ "role": "user", "content": item["content"] })),
            None => {}
        }
    }
    out
}

/// DeepSeek's reasoning must go back with the assistant message it came with.
fn carry(m: &mut Value, item: &Value) {
    if !item["reasoning_content"].is_null() && m["reasoning_content"].is_null() { m["reasoning_content"] = item["reasoning_content"].clone(); }
}

/// A chat reply message to items: its text first (if any, or when nothing else came back),
/// then each tool call. The reasoning, if any, rides on the first item.
fn items(message: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    let text = message["content"].as_str().unwrap_or("");
    if !text.trim().is_empty() || !message["tool_calls"].is_array() {
        let mut m = json!({ "type": "message", "role": "assistant", "content": [{ "type": "output_text", "text": text }] });
        if !message["extra_content"].is_null() { m["extra_content"] = message["extra_content"].clone(); }
        out.push(m);
    }
    for (i, c) in message["tool_calls"].as_array().into_iter().flatten().enumerate() {
        let id = c["id"].as_str().filter(|s| !s.is_empty()).map(str::to_string).unwrap_or_else(|| format!("call_{i}"));
        let args = match &c["function"]["arguments"] { Value::String(s) => s.clone(), Value::Null => "{}".into(), v => v.to_string() };
        let mut f = json!({ "type": "function_call", "call_id": id, "name": c["function"]["name"], "arguments": args });
        if !c["extra_content"].is_null() { f["extra_content"] = c["extra_content"].clone(); }
        out.push(f);
    }
    if let (Some(first), Some(r)) = (out.first_mut(), message.get("reasoning_content").filter(|r| !r.is_null())) {
        first["reasoning_content"] = r.clone();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_round_trip_keeps_ids_and_signatures() {
        let reply = json!({ "content": null, "tool_calls": [
            { "id": "a", "type": "function", "function": { "name": "list_gaps", "arguments": "{\"limit\":5}" }, "extra_content": { "google": { "thought_signature": "sig" } } },
            { "id": "b", "type": "function", "function": { "name": "trend_forecast", "arguments": "{}" } } ] });
        let mut input = vec![json!({ "role": "user", "content": "hi" })];
        input.extend(items(&reply));
        input.push(json!({ "type": "function_call_output", "call_id": "a", "output": "{}" }));
        input.push(json!({ "type": "function_call_output", "call_id": "b", "output": "{}" }));
        let m = messages("sys", &input);
        assert_eq!(m.len(), 5);
        assert_eq!(m[2]["tool_calls"].as_array().unwrap().len(), 2);
        assert_eq!(m[2]["tool_calls"][0]["extra_content"]["google"]["thought_signature"], "sig");
        assert_eq!(m[4]["tool_call_id"], "b");
    }

    #[test]
    fn reasoning_goes_back_with_its_message() {
        let reply = json!({ "content": "", "reasoning_content": "think", "tool_calls": [
            { "id": "a", "type": "function", "function": { "name": "list_gaps", "arguments": "{}" } } ] });
        let mut input = vec![json!({ "role": "user", "content": "hi" })];
        input.extend(items(&reply));
        input.push(json!({ "type": "function_call_output", "call_id": "a", "output": "{}" }));
        input.extend(items(&json!({ "content": "done", "reasoning_content": "more" })));
        let m = messages("sys", &input);
        assert_eq!(m[2]["reasoning_content"], "think");
        assert_eq!(m[4]["reasoning_content"], "more");
        assert_eq!(m[4]["content"], "done");
    }

    #[test]
    fn tools_lose_the_strict_fields() {
        let t = chat_tools(&crate::agent::tools::schemas());
        assert_eq!(t[0]["type"], "function");
        assert!(t[0]["function"]["parameters"].get("additionalProperties").is_none());
    }
}
