//! Loads document details for evidence references.

use super::model::{Evidence, EvidenceRef, Quote};
use crate::db::pdf_quotes::StoredQuote;
use crate::error::AppResult;
use rusqlite::{params_from_iter, Connection};
use std::collections::HashMap;

struct Info {
    title: String,
    year: Option<i32>,
    source: Option<String>,
    authors: String,
    cited_by: i64,
}

fn load(conn: &Connection, ids: &[i64]) -> AppResult<HashMap<i64, Info>> {
    let mut out = HashMap::new();
    // Placeholders are generated from the count only; values are bound as parameters.
    for chunk in ids.chunks(500) {
        let marks = vec!["?"; chunk.len()].join(",");
        let mut stmt = conn.prepare(&format!(
            "SELECT id, title, year, source_name, authors, cited_by FROM papers WHERE id IN ({marks})"
        ))?;
        let rows = stmt.query_map(params_from_iter(chunk.iter()), |r| {
            Ok((r.get::<_, i64>(0)?, Info { title: r.get(1)?, year: r.get(2)?, source: r.get(3)?, authors: r.get(4)?, cited_by: r.get(5)? }))
        })?;
        for row in rows {
            let (id, info) = row?;
            out.insert(id, info);
        }
    }
    Ok(out)
}

/// The first PDF quote naming one of the gap's own terms (at most two).
fn quote_on(quotes: Option<&Vec<StoredQuote>>, terms: &[String]) -> Option<Quote> {
    let terms: Vec<String> = terms.iter().take(2).map(|t| t.to_lowercase()).filter(|t| t.chars().count() > 2).collect();
    let q = quotes?.iter().find(|q| {
        let low = q.text.to_lowercase();
        terms.iter().any(|t| low.contains(t.as_str()))
    })?;
    Some(Quote { text: q.text.clone(), page: Some(q.page) })
}

/// Resolves references for several gaps, given with their terms, with one query per 500
/// documents. Evidence without a quote takes one from the document's PDF when it fits.
pub fn resolve_all(conn: &Connection, refs: &[(Vec<String>, Vec<EvidenceRef>)], pdf: &HashMap<i64, Vec<StoredQuote>>) -> AppResult<Vec<Vec<Evidence>>> {
    let mut ids: Vec<i64> = refs.iter().flat_map(|(_, list)| list).map(|r| r.paper_id).collect();
    ids.sort_unstable();
    ids.dedup();
    let info = load(conn, &ids)?;
    Ok(refs
        .iter()
        .map(|(terms, list)| {
            list.iter()
                .filter_map(|r| {
                    let i = info.get(&r.paper_id)?;
                    let quote = r.quote.clone().or_else(|| quote_on(pdf.get(&r.paper_id), terms));
                    let suggested = || pdf.get(&r.paper_id)?.iter().find(|q| q.kind == "gap");
                    let author_note = if quote.is_some() { None } else { suggested().map(|q| Quote { text: q.text.clone(), page: Some(q.page) }) };
                    Some(Evidence {
                        author_note,
                        paper_id: r.paper_id,
                        title: i.title.clone(),
                        year: i.year,
                        source: i.source.clone(),
                        authors: i.authors.clone(),
                        cited_by: i.cited_by,
                        role: r.role,
                        page: quote.as_ref().and_then(|q| q.page),
                        quote: quote.map(|q| q.text),
                    })
                })
                .collect()
        })
        .collect())
}

/// Most cited documents among `docs` (indices into the keyword network), newest first on ties.
pub fn top_docs(docs: &[usize], paper_ids: &[i64], years: &[Option<i32>], cited: &HashMap<i64, i64>, n: usize) -> Vec<i64> {
    let mut list: Vec<usize> = docs.to_vec();
    list.sort_by(|&a, &b| {
        let (ca, cb) = (cited.get(&paper_ids[a]).copied().unwrap_or(0), cited.get(&paper_ids[b]).copied().unwrap_or(0));
        cb.cmp(&ca).then(years[b].cmp(&years[a]))
    });
    list.into_iter().take(n).map(|d| paper_ids[d]).collect()
}
