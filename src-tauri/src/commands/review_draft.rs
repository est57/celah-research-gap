//! Literature-review draft for one semantic topic: OpenAI writes a synthesis from the
//! topic's most typical abstracts; citations are resolved against the collection.

use super::with_analysis;
use crate::analysis::review_draft::{cite, resolve, Cited};
use crate::analysis::{current_year, semantic};
use crate::db::embeddings;
use crate::error::{AppError, AppResult};
use crate::openai::{self, EMBED_MODEL};
use crate::AppState;
use rusqlite::params;
use serde::Serialize;
use serde_json::{json, Value};
use tauri::State;

/// Documents given to the model per topic, most typical first.
const SOURCES: usize = 12;

#[derive(Serialize)]
pub struct ReviewDraft {
    pub paragraphs: Vec<String>,
    /// Reference list of the cited documents, alphabetical.
    pub references: Vec<String>,
}

/// (citation, abstract) of the topic's most typical documents.
fn sources(conn: &rusqlite::Connection, ids: &[i64]) -> AppResult<Vec<(Cited, String, String)>> {
    // The full byline comes from paper_authors; the short display form is the fallback.
    let mut stmt = conn.prepare(
        "SELECT COALESCE((SELECT group_concat(name, '; ') FROM (SELECT name FROM main.paper_authors a WHERE a.paper_id = papers.id ORDER BY a.position)), authors),
                year, title, source_name, doi, substr(COALESCE(abstract, ''), 1, 900) FROM papers WHERE id = ?1",
    )?;
    let mut out = Vec::new();
    for id in ids {
        let row = stmt.query_row(params![id], |r| {
            let (authors, year, title): (String, Option<i32>, String) = (r.get(0)?, r.get(1)?, r.get(2)?);
            let (source, doi, abs): (Option<String>, Option<String>, String) = (r.get(3)?, r.get(4)?, r.get(5)?);
            Ok((cite(&authors, year, &title, source.as_deref(), doi.as_deref()), title, abs))
        });
        if let Ok(item) = row { out.push(item); }
    }
    Ok(out)
}

#[tauri::command]
pub async fn topic_review_draft(state: State<'_, AppState>, k: u32, topic: u32) -> AppResult<ReviewDraft> {
    let key = openai::key().await?;
    draft(state.inner(), &key, k, topic).await
}

pub async fn draft(state: &AppState, key: &str, k: u32, topic: u32) -> AppResult<ReviewDraft> {
    if k > 20 || topic > 20 {
        return Err(AppError::Invalid(crate::tr!("topik tidak dikenal", "unknown topic").into()));
    }
    let docs = with_analysis(state, |conn| {
        let topics = semantic::compute(conn, embeddings::load(conn, EMBED_MODEL)?, k as usize, current_year(conn)?)?.topics;
        let t = topics.get(topic as usize).ok_or_else(|| AppError::Invalid(crate::tr!("topik tidak dikenal", "unknown topic").into()))?;
        sources(conn, &t.members.iter().take(SOURCES).copied().collect::<Vec<_>>())
    })?;
    if docs.is_empty() {
        return Err(AppError::Invalid(crate::tr!("topik ini belum punya dokumen", "this topic has no documents yet").into()));
    }
    let lang = if crate::lang::english() { "English" } else { "Indonesian (formal academic style)" };
    let system = format!(
        "You write part of the literature review chapter of a thesis, in {lang}. From the numbered documents, write 2 to 4 paragraphs \
         that synthesise them: group shared approaches, compare methods and findings, note disagreements, and end with what remains \
         unstudied. Cite with the document numbers in square brackets, e.g. [2] or [1, 4]. Use only facts stated in the given abstracts; \
         never cite anything else and never write author names or years yourself."
    );
    let list: Vec<Value> = docs.iter().enumerate().map(|(i, (_, title, abs))| json!({ "n": i + 1, "title": title, "abstract": abs })).collect();
    let schema = json!({
        "type": "object", "additionalProperties": false, "required": ["paragraphs"],
        "properties": { "paragraphs": { "type": "array", "items": { "type": "string" } } }
    });
    let reply = openai::chat_json(&state.http, key, &system, &Value::Array(list).to_string(), "review", schema, openai::Effort::Low).await?;
    let cited: Vec<Cited> = docs.into_iter().map(|d| d.0).collect();
    let mut used: Vec<usize> = Vec::new();
    let paragraphs: Vec<String> = reply["paragraphs"].as_array().into_iter().flatten().filter_map(Value::as_str).take(6).map(|p| {
        let clean: String = p.chars().filter(|c| !c.is_control()).take(3000).collect();
        let (text, nums) = resolve(&clean, &cited);
        used.extend(nums.into_iter().filter(|n| !used.contains(n)).collect::<Vec<_>>());
        text
    }).collect();
    let mut references: Vec<String> = used.iter().map(|&n| cited[n - 1].full.clone()).collect();
    references.sort_by_key(|r| r.to_lowercase());
    Ok(ReviewDraft { paragraphs, references })
}
