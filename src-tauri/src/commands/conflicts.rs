//! Conflicting claims inside one semantic topic: OpenAI compares the topic's most typical
//! abstracts and names pairs that reach opposite conclusions on the same question. Such a
//! disagreement is often the strongest research gap. Pairs are checked against the input.

use super::with_analysis;
use crate::analysis::review_draft::{load, Cited};
use crate::analysis::{current_year, semantic};
use crate::db::conflicts::{self, Conflict};
use crate::db::embeddings;
use crate::error::{AppError, AppResult};
use crate::openai::{self, embed_model, Effort};
use crate::AppState;
use serde::Serialize;
use serde_json::{json, Value};
use tauri::State;

const SOURCES: usize = 25;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConflictView {
    #[serde(flatten)]
    pub conflict: Conflict,
    pub cite_a: String,
    pub cite_b: String,
}

fn view(conn: &rusqlite::Connection, list: Vec<Conflict>) -> Vec<ConflictView> {
    let short = |id: i64| load(conn, id).map(|c| c.0.short).unwrap_or_default();
    list.into_iter().map(|c| ConflictView { cite_a: short(c.paper_a), cite_b: short(c.paper_b), conflict: c }).collect()
}

#[tauri::command(async)]
pub fn topic_conflicts(state: State<'_, AppState>, title: String) -> AppResult<Vec<ConflictView>> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    Ok(view(&conn, conflicts::list(&conn, &title)?))
}

#[tauri::command]
pub async fn find_conflicts(state: State<'_, AppState>, k: u32, topic: u32, title: String) -> AppResult<Vec<ConflictView>> {
    let key = openai::key().await?;
    run(state.inner(), &key, k, topic, &title).await
}

pub async fn run(state: &AppState, key: &crate::ai::Ai, k: u32, topic: u32, title: &str) -> AppResult<Vec<ConflictView>> {
    let opening = state.opening();
    if k > 20 || topic > 20 || title.trim().is_empty() || title.chars().count() > 120 {
        return Err(AppError::Invalid(crate::tr!("topik tidak dikenal", "unknown topic").into()));
    }
    let docs: Vec<(i64, Cited, String, String)> = with_analysis(state, |conn| {
        let topics = semantic::compute(conn, embeddings::load(conn, embed_model())?, k as usize, current_year(conn)?)?.topics;
        let t = topics.get(topic as usize).ok_or_else(|| AppError::Invalid(crate::tr!("topik tidak dikenal", "unknown topic").into()))?;
        Ok(t.members.iter().take(SOURCES).filter_map(|&id| load(conn, id).ok().map(|(c, ti, ab)| (id, c, ti, ab))).collect())
    })?;
    if docs.len() < 2 {
        return Err(AppError::Invalid(crate::tr!("topik ini terlalu kecil untuk dibandingkan", "this topic is too small to compare").into()));
    }
    let lang = if crate::lang::english() { "English" } else { "formal academic Indonesian (bahasa Indonesia baku), in plain professional wording" };
    let system = format!(
        "You find disagreements between research papers. Among the numbered abstracts, list pairs whose findings or recommendations \
         are inconsistent on a comparable question: method A is best in one and another method is best in the other for a similar task, \
         an approach is called necessary in one and unnecessary in the other, a trade-off (accuracy, energy, latency, memory) goes in \
         opposite directions, or an effect is found in one and absent in the other. Base each pair only on what the abstracts state, and \
         return an empty list when there is no such pair. For each pair give what it is about and each paper's claim, in at most 25 \
         words each, in {lang}."
    );
    let list: Vec<Value> = docs.iter().enumerate().map(|(i, d)| json!({ "n": i + 1, "title": d.2, "abstract": d.3 })).collect();
    let schema = json!({
        "type": "object", "additionalProperties": false, "required": ["pairs"],
        "properties": { "pairs": { "type": "array", "items": { "type": "object", "additionalProperties": false,
            "required": ["a", "b", "about", "claim_a", "claim_b"],
            "properties": { "a": { "type": "integer" }, "b": { "type": "integer" }, "about": { "type": "string" },
                "claim_a": { "type": "string" }, "claim_b": { "type": "string" } } } } }
    });
    let reply = openai::chat_json(&state.http, key, &system, &Value::Array(list).to_string(), "conflicts", schema, Effort::Low).await?;
    let found = parse(&reply, &docs.iter().map(|d| d.0).collect::<Vec<_>>());
    let mut conn = state.db_of(opening)?;
    conflicts::replace(&mut conn, title.trim(), &found, key.provider.chat_model())?;
    Ok(view(&conn, found))
}

/// Pairs from the reply whose numbers point at two different given documents (`ids`, in
/// the order they were numbered) and whose texts are not empty.
pub fn parse(reply: &Value, ids: &[i64]) -> Vec<Conflict> {
    let clip = |v: &Value| v.as_str().map(|s| s.chars().filter(|c| !c.is_control()).take(300).collect::<String>()).filter(|s| !s.trim().is_empty());
    let pick = |v: &Value| v.as_u64().and_then(|n| ids.get((n as usize).checked_sub(1)?).copied());
    reply["pairs"].as_array().into_iter().flatten().filter_map(|p| {
        let (a, b) = (pick(&p["a"])?, pick(&p["b"])?);
        (a != b).then_some(Conflict { paper_a: a, paper_b: b, about: clip(&p["about"])?, claim_a: clip(&p["claim_a"])?, claim_b: clip(&p["claim_b"])? })
    }).take(8).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn keeps_pairs_that_point_at_two_given_documents() {
        let reply = serde_json::json!({ "pairs": [
            { "a": 2, "b": 6, "about": "Fall detection on MCUs", "claim_a": "Deep learning is needed", "claim_b": "Decision trees reach 99%" },
            { "a": 3, "b": 3, "about": "x", "claim_a": "y", "claim_b": "z" },
            { "a": 1, "b": 40, "about": "x", "claim_a": "y", "claim_b": "z" },
            { "a": 1, "b": 2, "about": " ", "claim_a": "y", "claim_b": "z" }
        ]});
        let found = super::parse(&reply, &[10, 20, 30, 40, 50, 60]);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].paper_a, found[0].paper_b), (20, 60));
    }
}
