//! Read-only agent tools: they look at the collection and the analyses and change nothing.
//! Every tool returns (data for the model, one-line summary for the user).

use crate::analysis::{current_year, forecast, gaps, semantic};
use crate::commands::with_analysis;
use crate::db::{embeddings, papers::like_pattern, stats};
use crate::error::{AppError, AppResult};
use crate::openai::embed_model;
use crate::{tr, AppState};
use serde_json::{json, Value};

pub type Out = (Value, String);

pub fn int(args: &Value, name: &str, min: i64, max: i64) -> AppResult<i64> {
    let v = args[name].as_i64().ok_or_else(|| AppError::Invalid(name.to_string()))?;
    Ok(v.clamp(min, max))
}

pub fn text(args: &Value, name: &str, max: usize) -> AppResult<String> {
    let v: String = args[name].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(max).collect();
    if v.trim().is_empty() { return Err(AppError::Invalid(name.to_string())); }
    Ok(v.trim().to_string())
}

pub fn overview(state: &AppState) -> AppResult<Out> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    let s = stats::collection(&conn)?;
    let fields: Vec<Value> = s.fields.iter().map(|f| serde_json::to_value(f).unwrap_or(Value::Null)).collect();
    let note = tr!(format!("{} dokumen, {} dianalisis", s.total, s.analyzed), format!("{} documents, {} analysed", s.total, s.analyzed));
    Ok((json!({ "total": s.total, "analyzed": s.analyzed, "filter_active": s.filtered, "sources": s.origins.iter().map(|o| serde_json::to_value(o).unwrap_or(Value::Null)).collect::<Vec<_>>(), "fields": fields }), note))
}

pub fn list_gaps(state: &AppState, args: &Value) -> AppResult<Out> {
    let limit = int(args, "limit", 1, 20)? as usize;
    let list = with_analysis(state, gaps::compute)?;
    let items: Vec<Value> = list.gaps.iter().take(limit).map(|g| json!({
        "key": g.key, "kind": g.kind, "title": g.title, "statement": g.statement, "terms": g.terms, "score": g.score,
        "confidence": g.confidence, "review_status": g.status, "evidence_documents": g.evidence.len(),
        "recent_check": g.check.as_ref().map(|c| json!({ "matching_recent_papers": c.matching, "verdict": c.verdict })),
    })).collect();
    let note = tr!(format!("{} kandidat celah", list.gaps.len()), format!("{} gap candidates", list.gaps.len()));
    Ok((json!({ "documents": list.documents, "keyword_field": list.field, "gaps": items }), note))
}

pub fn forecast(state: &AppState) -> AppResult<Out> {
    let f = with_analysis(state, forecast::from_conn)?;
    let items: Vec<Value> = f.keywords.iter().filter(|k| k.status != "stable").take(25).map(|k| json!({
        "keyword": k.label, "status": k.status, "confident": k.confident, "documents": k.documents,
        "share_last_year": k.shares.last(), "forecast_next_year": k.next.first().map(|p| json!({ "year": p.year, "share": p.share, "low": p.low, "high": p.high })),
        "share_growth_per_year": k.growth, "citation_speed_vs_collection": k.citation_ratio,
    })).collect();
    let rising = f.keywords.iter().filter(|k| k.status == "rising").count();
    let note = tr!(format!("{rising} kata kunci diprediksi naik"), format!("{rising} keywords forecast to rise"));
    Ok((json!({ "years": [f.from, f.to], "papers_per_year": f.totals, "keywords": items }), note))
}

pub fn topics(state: &AppState) -> AppResult<Out> {
    let t = with_analysis(state, |conn| semantic::compute(conn, embeddings::load(conn, embed_model())?, 0, current_year(conn)?))?;
    if t.topics.is_empty() {
        let note = tr!("belum ada vektor makna", "no meaning vectors yet").to_string();
        return Ok((json!({ "topics": [], "hint": "No meaning vectors yet: call build_vectors first." }), note));
    }
    let items: Vec<Value> = t.topics.iter().map(|tp| json!({
        "topic_id": tp.id, "size": tp.size, "terms": tp.terms, "recent_share": tp.recent_share,
        "typical_titles": tp.samples.iter().map(|s| &s.title).collect::<Vec<_>>(),
    })).collect();
    let note = tr!(format!("{} topik dari {} dokumen", t.topics.len(), t.documents), format!("{} topics from {} documents", t.topics.len(), t.documents));
    Ok((json!({ "documents": t.documents, "collection_recent_share": t.collection_recent_share, "topics": items }), note))
}

pub fn search_collection(state: &AppState, args: &Value) -> AppResult<Out> {
    let query = text(args, "query", 200)?;
    let limit = int(args, "limit", 1, 30)?;
    let rows: Vec<Value> = with_analysis(state, |conn| {
        let mut stmt = conn.prepare(
            "SELECT id, title, year, authors, source_name, cited_by FROM papers
             WHERE title LIKE ?1 ESCAPE '\\' OR abstract LIKE ?1 ESCAPE '\\' OR keywords LIKE ?1 ESCAPE '\\'
             ORDER BY cited_by DESC LIMIT ?2",
        )?;
        let found = stmt.query_map(rusqlite::params![like_pattern(&query), limit], |r| Ok(json!({
            "id": r.get::<_, i64>(0)?, "title": r.get::<_, String>(1)?, "year": r.get::<_, Option<i32>>(2)?,
            "authors": r.get::<_, String>(3)?, "source": r.get::<_, Option<String>>(4)?, "cited_by": r.get::<_, i64>(5)?,
        })))?;
        Ok(found.collect::<Result<Vec<_>, _>>()?)
    })?;
    let note = tr!(format!("{} dokumen cocok dengan \"{query}\"", rows.len()), format!("{} documents match \"{query}\"", rows.len()));
    Ok((json!({ "documents": rows }), note))
}
