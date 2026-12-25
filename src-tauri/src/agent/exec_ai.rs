//! Agent tools that call OpenAI or change data. The two that add documents or replace
//! earlier suggestions run only after the user approved them (see agent::mod).

use super::exec::{int, text, Out};
use crate::commands::{ai_screen, conflicts, deep_check, review_draft, search::run_source, semantic};
use crate::db::review_drafts;
use crate::error::{AppError, AppResult};
use crate::search::{SearchQuery, Source};
use crate::{tr, validate, AppState};
use serde_json::{json, Value};

pub async fn deep(state: &AppState, key: &crate::ai::Ai, args: &Value) -> AppResult<Out> {
    let gap = text(args, "gap_key", 300)?;
    let d = deep_check::run(state, key, &gap).await?;
    let quotes: Vec<Value> = d.evidence.iter().take(8).map(|e| json!({ "stance": e.stance, "quote": e.quote, "title": e.title, "year": e.year, "source": e.source })).collect();
    let verdict = match d.verdict.as_str() {
        "open" => tr!("masih terbuka", "still open"),
        "answered" => tr!("sudah terjawab", "already answered"),
        _ => tr!("sebagian terjawab", "partly answered"),
    };
    let score = format!("{:.2}", d.feasibility);
    let note = tr!(format!("Celah {verdict}, kelayakan {}", score.replace('.', ",")), format!("Gap {verdict}, feasibility {score}"));
    Ok((json!({ "verdict": d.verdict, "summary": d.summary, "feasibility": d.feasibility, "feasibility_parts": d.parts,
        "methods": d.methods, "datasets": d.datasets, "public_datasets": d.public_datasets,
        "recent_papers_with_all_terms": d.recent_matching, "verified_quotes": quotes }), note))
}

pub async fn vectors(state: &AppState, key: &crate::ai::Ai) -> AppResult<Out> {
    let mut made = 0;
    for _ in 0..4 {
        let r = semantic::embed(state, key).await?;
        made += r.embedded;
        if let Some(e) = r.error { return Err(AppError::Http(e)); }
        if r.remaining == 0 || r.embedded == 0 { break; }
    }
    Ok((json!({ "created": made }), tr!(format!("{made} vektor dibuat"), format!("{made} vectors created"))))
}

pub async fn conflicts(state: &AppState, key: &crate::ai::Ai, args: &Value) -> AppResult<Out> {
    let (topic, title) = (int(args, "topic_id", 0, 20)? as u32, text(args, "title", 120)?);
    let found = conflicts::run(state, key, 0, topic, &title).await?;
    let items: Vec<Value> = found.iter().map(|c| json!({ "about": c.conflict.about, "claim_a": c.conflict.claim_a, "cite_a": c.cite_a, "claim_b": c.conflict.claim_b, "cite_b": c.cite_b })).collect();
    let note = tr!(format!("{} pasangan temuan yang bertentangan", items.len()), format!("{} conflicting pairs", items.len()));
    Ok((json!({ "conflicts": items }), note))
}

pub async fn draft(state: &AppState, key: &crate::ai::Ai, args: &Value) -> AppResult<Out> {
    let opening = state.opening();
    let (topic, title) = (int(args, "topic_id", 0, 20)? as u32, text(args, "title", 120)?);
    let d = review_draft::draft(state, key, 0, topic).await?;
    {
        let conn = state.db_of(opening)?;
        review_drafts::save(&conn, &title, &d.paragraphs, &d.references, key.provider.chat_model())?;
    }
    let note = tr!(format!("draf \"{title}\" disimpan ({} paragraf)", d.paragraphs.len()), format!("draft \"{title}\" saved ({} paragraphs)", d.paragraphs.len()));
    Ok((json!({ "saved_as": title, "paragraphs": d.paragraphs, "references": d.references.len() }), note))
}

pub async fn search(state: &AppState, args: &Value) -> AppResult<Out> {
    let opening = state.opening();
    let query = validate::query(&text(args, "query", 300)?)?;
    let (from, to) = validate::year_range(int(args, "year_from", 1900, 2100)? as i32, int(args, "year_to", 1900, 2100)? as i32)?;
    let wanted: Vec<Source> = args["sources"].as_array().into_iter().flatten().filter_map(|s| match s.as_str()? {
        "openalex" => Some(Source::Openalex), "pubmed" => Some(Source::Pubmed), "crossref" => Some(Source::Crossref), _ => None,
    }).collect();
    let sources = validate::sources(&wanted)?;
    let chosen = sources.clone();
    let q = SearchQuery { text: query, year_from: from, year_to: to, doc_type: None, max_results: 200 };
    let (mut added, mut reports) = (0, Vec::new());
    for s in sources {
        match run_source(state, opening, s, &q).await {
            Ok((fetched, inserted, dup, _)) => { added += inserted; reports.push(json!({ "source": s.label(), "fetched": fetched, "new": inserted, "duplicates": dup })); }
            Err(e) => reports.push(json!({ "source": s.label(), "error": e.to_string() })),
        }
    }
    crate::commands::search::log(state, opening, &q, &chosen, Value::Array(reports.clone()).to_string());
    Ok((json!({ "sources": reports, "added": added }), tr!(format!("{added} dokumen baru ditambahkan"), format!("{added} new documents added"))))
}

pub async fn screening(state: &AppState, key: &crate::ai::Ai, args: &Value) -> AppResult<Out> {
    let r = ai_screen::suggest(state, key, &text(args, "criteria", 3000)?).await?;
    let note = tr!(format!("{} saran skrining, {} dokumen tersisa", r.suggested, r.remaining), format!("{} screening suggestions, {} documents left", r.suggested, r.remaining));
    Ok((json!({ "suggested": r.suggested, "remaining": r.remaining, "error": r.error }), note))
}
