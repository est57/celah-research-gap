//! Semantic topics: documents grouped by the meaning of their title and abstract
//! (embedding vectors, cosine k-means), each topic described by its most distinctive
//! terms, its most typical documents and how recent it is.

use super::kwfield::Field;
use super::semantic_kmeans::{dot, kmeans, normalized};
use crate::error::AppResult;
use rusqlite::Connection;
use serde::Serialize;
use std::collections::HashMap;

const TERMS: usize = 6;
const SAMPLES: usize = 3;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sample {
    pub paper_id: i64,
    pub title: String,
    pub year: Option<i32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SemanticTopic {
    pub id: usize,
    pub size: usize,
    pub terms: Vec<String>,
    pub samples: Vec<Sample>,
    /// Share of the topic's dated documents from the last three complete years.
    pub recent_share: f64,
    /// Every document of the topic, most typical first.
    #[serde(skip)]
    pub members: Vec<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SemanticTopics {
    pub documents: usize,
    pub topics: Vec<SemanticTopic>,
    pub collection_recent_share: f64,
}

/// About one topic per 25 documents, between 3 and 12; `k` > 0 overrides.
pub fn auto_k(n: usize, k: usize) -> usize {
    let k = if k > 0 { k } else { (n / 25).clamp(3, 12) };
    k.min(n.max(1))
}

pub fn compute(conn: &Connection, vectors: Vec<(i64, Vec<f32>)>, k: usize, current_year: i32) -> AppResult<SemanticTopics> {
    let n = vectors.len();
    if n < 6 {
        return Ok(SemanticTopics { documents: n, topics: Vec::new(), collection_recent_share: 0.0 });
    }
    let ids: Vec<i64> = vectors.iter().map(|v| v.0).collect();
    let vs: Vec<Vec<f32>> = vectors.into_iter().map(|v| normalized(v.1)).collect();
    let k = auto_k(n, k);
    let label = kmeans(&vs, k);
    let mut meta: HashMap<i64, (String, Option<i32>, Vec<String>)> = HashMap::new();
    let mut stmt = conn.prepare(&format!("SELECT id, title, year, {} FROM papers", Field::TitleTerms.column()))?;
    for row in stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<i32>>(2)?, r.get::<_, String>(3)?)))? {
        let (id, title, year, text) = row?;
        let terms = Field::TitleTerms.terms(Some(&text)).into_iter().map(|(_, l)| l).collect();
        meta.insert(id, (title, year, terms));
    }
    let recent = |docs: &[usize]| -> f64 {
        let years: Vec<i32> = docs.iter().filter_map(|&d| meta.get(&ids[d]).and_then(|m| m.1)).collect();
        let r = years.iter().filter(|&&y| y >= current_year - 3 && y < current_year).count();
        if years.is_empty() { 0.0 } else { r as f64 / years.len() as f64 }
    };
    let mut global: HashMap<&str, usize> = HashMap::new();
    for m in meta.values() { for t in &m.2 { *global.entry(t.as_str()).or_default() += 1; } }
    let mut topics = Vec::new();
    for c in 0..k {
        let docs: Vec<usize> = (0..n).filter(|&d| label[d] == c).collect();
        if docs.is_empty() { continue; }
        let mut local: HashMap<&str, usize> = HashMap::new();
        for &d in &docs { for t in meta.get(&ids[d]).map(|m| m.2.as_slice()).unwrap_or_default() { *local.entry(t.as_str()).or_default() += 1; } }
        // Distinctive terms: frequent here, rare elsewhere (lift times log count).
        let mut terms: Vec<(&str, f64)> = local.iter().filter(|(_, &c)| c >= 2)
            .map(|(t, &c)| (*t, (c as f64 / docs.len() as f64) / (global[t] as f64 / meta.len() as f64) * (c as f64).ln_1p())).collect();
        terms.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
        let center = normalized(docs.iter().fold(vec![0.0f32; vs[0].len()], |mut s, &d| { s.iter_mut().zip(&vs[d]).for_each(|(a, x)| *a += x); s }));
        let mut typical = docs.clone();
        typical.sort_by(|&a, &b| dot(&vs[b], &center).total_cmp(&dot(&vs[a], &center)));
        let samples = typical.iter().take(SAMPLES).filter_map(|&d| meta.get(&ids[d]).map(|m| Sample { paper_id: ids[d], title: m.0.clone(), year: m.1 })).collect();
        topics.push(SemanticTopic { id: 0, size: docs.len(), terms: terms.iter().take(TERMS).map(|t| t.0.to_string()).collect(), samples, recent_share: recent(&docs), members: typical.iter().map(|&d| ids[d]).collect() });
    }
    topics.sort_by_key(|t| std::cmp::Reverse(t.size));
    topics.iter_mut().enumerate().for_each(|(i, t)| t.id = i);
    Ok(SemanticTopics { documents: n, topics, collection_recent_share: recent(&(0..n).collect::<Vec<_>>()) })
}

#[cfg(test)]
mod tests {
    #[test]
    fn separates_two_directions() {
        let vs: Vec<Vec<f32>> = (0..10).map(|i| if i % 2 == 0 { vec![1.0, 0.1 * i as f32] } else { vec![0.1 * i as f32, 1.0] }).map(super::super::semantic_kmeans::normalized).collect();
        let l = super::kmeans(&vs, 2);
        assert!((0..10).all(|i| l[i] == l[i % 2]), "{l:?}");
        assert_ne!(l[0], l[1]);
        assert_eq!(super::auto_k(500, 0), 12);
        assert_eq!(super::auto_k(40, 0), 3);
    }
}
