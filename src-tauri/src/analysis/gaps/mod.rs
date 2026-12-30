//! Gap Explorer: gap candidates from several detectors, each backed by documents.

mod cells;
mod evidence;
pub mod framing;
mod ctx;
mod explicit;
mod fronts;
mod ideas;
pub mod lookup;
mod meeting;
pub mod model;
mod pair_text;
pub(crate) mod pairs;
mod structural;
mod themes;

use super::cooccur;
use super::current_year;
use crate::db::checks::{self, ANSWERED_AT};
use crate::db::reviews;
use crate::error::AppResult;
pub use ctx::Ctx;
use model::{confidence, score, Draft, Gap, Kind};
use rusqlite::Connection;
use serde::Serialize;
use std::collections::HashMap;

const WORDS: usize = 250;
const MAX_GAPS: usize = 30;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GapList {
    pub documents: usize,
    pub field: &'static str,
    pub gaps: Vec<Gap>,
    /// Keywords found in more than half of the documents (usually the search terms), with
    /// their share; they are left out of gap combinations.
    pub anchors: Vec<(String, f64)>,
}

/// Weights for Kebaruan (novelty), Bukti (evidence) and Momentum (for a map cell: coverage), per kind.
fn weights(kind: Kind) -> [f64; 3] {
    match kind {
        Kind::Explicit => [0.3, 0.45, 0.25],
        Kind::Emerging => [0.35, 0.25, 0.4],
        Kind::Idea | Kind::Evidence => [0.5, 0.3, 0.2],
        Kind::Front => [0.45, 0.3, 0.25],
        _ => [0.5, 0.25, 0.25],
    }
}

pub fn compute(conn: &Connection) -> AppResult<GapList> {
    let field = cooccur::best_field(conn)?;
    let net = cooccur::build(conn, field, WORDS)?;
    let mut stmt = conn.prepare("SELECT id, cited_by FROM papers")?;
    let cited: HashMap<i64, i64> = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
    let ctx = Ctx::new(net, current_year(conn)?, cited);

    let pdf = crate::db::pdf_quotes::all(conn)?;
    let mut drafts: Vec<Draft> = Vec::new();
    if !ctx.net.labels.is_empty() {
        drafts.extend(pairs::detect(&ctx));
        drafts.extend(themes::detect(&ctx));
        drafts.extend(structural::detect(&ctx));
        drafts.extend(explicit::detect(conn, &ctx, &pdf)?);
    }
    drafts.extend(fronts::detect(conn, &ctx)?);
    drafts.extend(ideas::detect(conn)?);
    let (from_map, mut words) = cells::detect(conn)?;
    drafts.extend(from_map);
    drafts.dedup_by(|a, b| a.key == b.key);
    // The collection's most frequent keyword anchors verification searches to its topic,
    // so "feature extraction" does not pull in papers from unrelated fields.
    if let Some(anchor) = ctx.net.labels.first().cloned() {
        // A map cell carries the topic the researcher chose for it.
        for d in drafts.iter_mut().filter(|d| d.kind != Kind::Evidence) {
            let low = anchor.to_lowercase();
            if !d.terms.iter().any(|t| t.to_lowercase().contains(&low) || low.contains(&t.to_lowercase())) {
                d.terms.push(anchor.clone());
            }
        }
    }

    let refs: Vec<_> = drafts.iter().map(|d| (d.terms.clone(), d.evidence.clone())).collect();
    let resolved = evidence::resolve_all(conn, &refs, &pdf)?;
    let reviews = reviews::all(conn)?;
    let mut checks = checks::all(conn)?;
    let mut gaps: Vec<Gap> = drafts
        .into_iter()
        .zip(resolved)
        // Every gap must be backed by at least one document.
        .filter(|(_, ev)| !ev.is_empty())
        .map(|(mut d, ev)| {
            let check = checks.remove(&d.key);
            let w = weights(d.kind);
            let mut s = score(&d.parts, &w);
            let total: f64 = w.iter().sum();
            for (p, wi) in d.parts.iter_mut().zip(w) {
                p.weight = (wi / total * 100.0).round() / 100.0;
            }
            // Recent papers that already cover every term lower the score, by up to half.
            if let Some(c) = &check {
                let unanswered = 1.0 - (c.matching as f64 / ANSWERED_AT as f64).min(1.0);
                d.parts.push(model::part(crate::tr!("Belum dijawab", "Unanswered"), unanswered).because(crate::tr!(
                    format!("{} paper terbaru sudah memuat semua istilahnya, sehingga skor dikalikan {}", c.matching, crate::lang::decimal(0.5 + 0.5 * unanswered, 2)),
                    format!("{} recent papers already contain every term; the score is multiplied by {:.2}", c.matching, 0.5 + 0.5 * unanswered)
                )));
                s *= 0.5 + 0.5 * unanswered;
            }
            let s = (s * 100.0).round() / 100.0;
            let (status, note) = reviews.get(&d.key).cloned().unwrap_or_default();
            let framing = framing::frame(d.kind, d.terms.first().map_or("", String::as_str), d.terms.get(1).map(String::as_str));
            Gap {
                words: words.remove(&d.key).unwrap_or_else(|| d.terms.clone()),
                confidence: confidence(s, ev.len()),
                key: d.key, kind: d.kind, title: d.title, statement: d.statement, terms: d.terms, score: s,
                parts: d.parts, signals: d.signals, evidence: ev, framing, status, note, check,
            }
        })
        .collect();
    gaps.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.key.cmp(&b.key)));
    // What the researcher saved always stays; detected candidates fill the rest of the list.
    let (mine, mut found): (Vec<Gap>, Vec<Gap>) = gaps.into_iter().partition(|g| matches!(g.kind, Kind::Idea | Kind::Evidence));
    found.truncate(MAX_GAPS);
    let mut gaps: Vec<Gap> = mine.into_iter().chain(found).collect();
    gaps.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.key.cmp(&b.key)));
    let n = ctx.net.years.len().max(1) as f64;
    let anchors = (0..ctx.net.labels.len()).filter(|&w| ctx.is_anchor(w)).map(|w| (ctx.net.labels[w].clone(), ctx.net.docs[w].len() as f64 / n)).collect();
    Ok(GapList { documents: ctx.net.years.len(), field: field.label(), gaps, anchors })
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod cells_tests;
#[cfg(test)]
mod fronts_tests;
