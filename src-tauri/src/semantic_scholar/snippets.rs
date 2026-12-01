//! Passages from the full text of open papers (Semantic Scholar snippet search). Without
//! an API key the shared quota is usually exhausted, so callers treat this as optional.

use super::SERVICE;
use crate::error::AppResult;
use crate::http;
use serde_json::Value;

const URL: &str = "https://api.semanticscholar.org/graph/v1/snippet/search";
const LIMIT: &str = "10";
const MAX_REPLY: usize = 2 * 1024 * 1024;
const MAX_TEXT: usize = 1200;

pub struct Snippet {
    pub title: String,
    pub text: String,
}

/// Up to ten full-text passages for `query`; fields are read loosely so a changed
/// response shape yields fewer snippets rather than an error.
pub async fn search(client: &reqwest::Client, query: &str, api_key: &str) -> AppResult<Vec<Snippet>> {
    let res = client.get(URL).query(&[("query", query), ("limit", LIMIT)]).header("x-api-key", http::secret_header(api_key)?).send().await?;
    http::check(&res, SERVICE)?;
    let body: Value = serde_json::from_slice(&http::body_limited(res, MAX_REPLY, SERVICE).await?).unwrap_or(Value::Null);
    Ok(body["data"].as_array().into_iter().flatten().filter_map(|d| {
        let text: String = d["snippet"]["text"].as_str()?.chars().filter(|c| !c.is_control()).take(MAX_TEXT).collect();
        let title = d["paper"]["title"].as_str().unwrap_or("").to_string();
        (!text.trim().is_empty()).then_some(Snippet { title, text })
    }).collect())
}
