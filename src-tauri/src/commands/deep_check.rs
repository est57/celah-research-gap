//! Deep check of one gap: gathers passages (full-text snippets when a Semantic Scholar key
//! is set, abstracts of new papers from OpenAlex, abstracts in the collection), asks
//! OpenAI to judge them, then keeps only verifiable quotes and scores feasibility.

use super::with_analysis;
use crate::analysis::deep_check::{feasibility, quote_is_real, DeepCheck, Evidence, Passage};
use crate::analysis::gaps::{self, lookup::Lookup};
use crate::analysis::current_year;
use crate::db::deep_checks;
use crate::error::{AppError, AppResult};
use crate::openai::{self, Effort};
use crate::search::SearchQuery;
use crate::secrets::{self, Service};
use crate::{semantic_scholar, verify, AppState};
use serde_json::{json, Value};
use tauri::State;

const MAX_PASSAGES: usize = 24;

#[tauri::command(async)]
pub fn get_deep_check(state: State<'_, AppState>, gap_key: String) -> AppResult<Option<Value>> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    deep_checks::get(&conn, &gap_key)
}

#[tauri::command]
pub async fn deep_check_gap(state: State<'_, AppState>, gap_key: String) -> AppResult<DeepCheck> {
    if gap_key.is_empty() || gap_key.len() > 300 {
        return Err(AppError::Invalid(crate::tr!("celah tidak dikenal", "unknown gap").into()));
    }
    let key = openai::key().await?;
    run(state.inner(), &key, &gap_key).await
}

struct Gathered {
    statement: String,
    terms: Vec<String>,
    lookup: Lookup,
    /// Abstracts of related collection documents.
    passages: Vec<Passage>,
    year: i32,
}

fn gather(state: &AppState, gap_key: &str) -> AppResult<Gathered> {
    with_analysis(state, |conn| {
        let gap = gaps::compute(conn)?.gaps.into_iter().find(|g| g.key == gap_key)
            .ok_or_else(|| AppError::Invalid(crate::tr!("celah tidak ditemukan; muat ulang Gap Explorer", "gap not found; reload Gap Explorer").into()))?;
        let lookup = Lookup::of(conn, &gap)?;
        let mut stmt = conn.prepare("SELECT id, title, year, COALESCE(abstract, ''), COALESCE(keywords, '') FROM papers ORDER BY cited_by DESC")?;
        let evidence: Vec<i64> = gap.evidence.iter().map(|e| e.paper_id).collect();
        let mut passages = Vec::new();
        for row in stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<i32>>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?)))? {
            let (id, title, year, abs, keywords) = row?;
            // Evidence documents always count; one without an abstract (Scopus API records,
            // Crossref) is read from its title and keywords, so the check still has text.
            let text = if abs.trim().is_empty() { format!("{title}. {keywords}") } else { abs };
            if evidence.contains(&id) || lookup.matches(&title, Some(&text), &[]) {
                passages.push(Passage { source: "collection".into(), title, year, text: text.chars().take(1200).collect() });
            }
            if passages.len() >= 10 { break; }
        }
        Ok(Gathered { statement: format!("{}. {}", gap.title, gap.statement), terms: gap.terms, lookup, passages, year: current_year(conn)? })
    })
}

pub async fn run(state: &AppState, key: &crate::ai::Ai, gap_key: &str) -> AppResult<DeepCheck> {
    let opening = state.opening();
    let Gathered { statement, terms, lookup, mut passages, year } = gather(state, gap_key)?;
    let query = lookup.query();
    let (oa_key, s2_key) = tauri::async_runtime::spawn_blocking(|| (secrets::get(Service::Openalex), secrets::get(Service::SemanticScholar)))
        .await.map_err(|_| AppError::Internal)?;
    // New papers outside the collection: competition, and recent passages.
    let search = SearchQuery { text: query.clone(), year_from: year - 1, year_to: year, doc_type: None, max_results: 50 };
    let found = lookup.find(&state.http, &search, oa_key.ok().flatten().as_deref()).await.unwrap_or_default();
    let recent: Vec<_> = {
        let conn = state.db_of(opening)?;
        found.into_iter().filter(|p| lookup.matches(&p.title, p.abstract_text.as_deref(), &p.countries) && !verify::in_collection(&conn, p).unwrap_or(false)).collect()
    };
    let recent_matching = recent.len();
    for p in recent.iter().filter(|p| p.abstract_text.is_some()).take(6) {
        passages.push(Passage { source: "recent".into(), title: p.title.clone(), year: p.year, text: p.abstract_text.clone().unwrap_or_default().chars().take(1200).collect() });
    }
    let mut fulltext_used = false;
    if let Some(s2) = s2_key.ok().flatten() {
        if let Ok(snips) = semantic_scholar::snippets::search(&state.http, &lookup.plain(), &s2).await {
            fulltext_used = !snips.is_empty();
            passages.extend(snips.into_iter().take(8).map(|s| Passage { source: "fulltext".into(), title: s.title, year: None, text: s.text }));
        }
    }
    passages.truncate(MAX_PASSAGES);
    if passages.is_empty() {
        return Err(AppError::Invalid(crate::tr!("tidak ada teks untuk diperiksa pada celah ini", "there is no text to check for this gap").into()));
    }
    let lang = if crate::lang::english() { "English" } else { "formal academic Indonesian (bahasa Indonesia baku), in plain professional wording" };
    let system = format!(
        "You check whether a research gap is still open. For each numbered passage say if it supports the gap (it is still unstudied, \
         a limitation or future work), challenges it (the passage already does or reports it), or is neutral, and copy one exact quote of at \
         most 40 words from that passage. Also list the methods and the named datasets the passages use, marking a dataset public only when \
         the passage says it is public, open or a known benchmark. Write the verdict summary (one or two sentences) in {lang}."
    );
    let list: Vec<Value> = passages.iter().enumerate().map(|(i, p)| json!({ "n": i + 1, "title": p.title, "text": p.text })).collect();
    // Spelled out in English so app wording ("tema motor" = the field's main, developed
    // themes in the thematic map) is not misread, with the competition count as context.
    let user = format!(
        "The gap claims that research combining these terms is rare or missing: {}.\nDescription from the app (\"motor theme\" means the field's main, well-developed themes): {statement}\n\
         {recent_matching} papers from the last 12 months already contain all of these terms.\nA passage challenges the gap when it already studies the combination; it supports the gap when it states the combination is unstudied, limited or future work.\n\nPassages (JSON):\n{}",
        terms.join(" + "),
        Value::Array(list)
    );
    let schema = json!({
        "type": "object", "additionalProperties": false, "required": ["verdict", "summary", "passages", "methods", "datasets"],
        "properties": {
            "verdict": { "type": "string", "enum": ["open", "partly", "answered"] },
            "summary": { "type": "string" },
            "passages": { "type": "array", "items": { "type": "object", "additionalProperties": false, "required": ["n", "stance", "quote"],
                "properties": { "n": { "type": "integer" }, "stance": { "type": "string", "enum": ["supports", "challenges", "neutral"] }, "quote": { "type": "string" } } } },
            "methods": { "type": "array", "items": { "type": "string" } },
            "datasets": { "type": "array", "items": { "type": "object", "additionalProperties": false, "required": ["name", "public"],
                "properties": { "name": { "type": "string" }, "public": { "type": "boolean" } } } }
        }
    });
    let reply = openai::chat_json(&state.http, key, &system, &user, "deep_check", schema, Effort::Low).await?;
    let clip = |s: &str, n: usize| s.chars().filter(|c| !c.is_control()).take(n).collect::<String>();
    let evidence: Vec<Evidence> = reply["passages"].as_array().into_iter().flatten().filter_map(|it| {
        let p = passages.get((it["n"].as_u64()? as usize).checked_sub(1)?)?;
        let quote = clip(it["quote"].as_str()?, 400);
        let stance = it["stance"].as_str()?.to_string();
        (stance != "neutral" && quote_is_real(&quote, &p.text)).then(|| Evidence { source: p.source.clone(), title: p.title.clone(), year: p.year, stance, quote })
    }).collect();
    let names = |v: &Value| v.as_array().into_iter().flatten().filter_map(|s| s.as_str().map(|s| clip(s, 60))).take(12).collect::<Vec<_>>();
    let methods = names(&reply["methods"]);
    let sets: Vec<(String, bool)> = reply["datasets"].as_array().into_iter().flatten().filter_map(|d| Some((clip(d["name"].as_str()?, 60), d["public"].as_bool()?))).take(12).collect();
    let public_datasets: Vec<String> = sets.iter().filter(|d| d.1).map(|d| d.0.clone()).collect();
    let (score, parts) = feasibility(public_datasets.len(), sets.len(), methods.len(), recent_matching);
    let verdict = match reply["verdict"].as_str() { Some(v @ ("open" | "partly" | "answered")) => v.to_string(), _ => "partly".into() };
    let result = DeepCheck {
        verdict, summary: clip(reply["summary"].as_str().unwrap_or(""), 600), evidence, feasibility: score, parts, methods,
        datasets: sets.into_iter().map(|d| d.0).collect(), public_datasets, recent_matching, fulltext_used,
    };
    let conn = state.db_of(opening)?;
    deep_checks::save(&conn, gap_key, &result, key.provider.chat_model())?;
    Ok(result)
}
