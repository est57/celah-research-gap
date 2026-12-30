//! "Matrix" gaps: two frequent keywords that appear together far less often
//! than their frequencies predict (observed / expected co-occurrence).

use super::model::{part, score, Draft};
use super::pair_text::draft;
use super::ctx::share_word;
use super::Ctx;
use crate::tr;

const TOP_WORDS: usize = 60;
const MIN_EXPECTED: f64 = 3.0;
const MAX_RATIO: f64 = 0.35;
const MAX_RESULTS: usize = 6;
/// A keyword may appear in at most this many results, so one hub does not dominate.
const MAX_PER_WORD: usize = 2;

/// Context similarity above which two keywords are treated as substitutes. On four collections
/// this caught 96% of keywords split at random into two names and kept 89% of the rare pairs.
const MAX_CONTEXT_SIMILARITY: f64 = 0.25;

/// How much more often each pair of the top `n` keywords meets than chance predicts
/// (positive pointwise mutual information). Raw counts would make all keywords look alike,
/// because every one of them mostly meets the same few common keywords. Anchors say nothing
/// about a keyword's context, so their columns stay empty.
fn associations(ctx: &Ctx, n: usize) -> Vec<Vec<f64>> {
    let net = &ctx.net;
    let mut out = vec![vec![0.0; n]; n];
    for (&(i, j), &c) in &net.pairs {
        if i < n && j < n {
            let v = ((c * net.years.len() as i64) as f64 / (net.freq[i] * net.freq[j]) as f64).ln().max(0.0);
            out[i][j] = if ctx.is_anchor(j) { 0.0 } else { v };
            out[j][i] = if ctx.is_anchor(i) { 0.0 } else { v };
        }
    }
    out
}

/// Cosine similarity of two keywords' associations with the other top keywords.
/// Synonyms ("chest radiography" / "chest x-ray") rarely appear together but share the same
/// neighbours; real gaps (a method and a field that never met) have different neighbours.
fn context_similarity(assoc: &[Vec<f64>], i: usize, j: usize) -> f64 {
    let (mut dot, mut ni, mut nj) = (0.0, 0.0, 0.0);
    for (k, (a, b)) in assoc[i].iter().zip(&assoc[j]).enumerate() {
        if k != i && k != j {
            dot += a * b;
            ni += a * a;
            nj += b * b;
        }
    }
    if ni == 0.0 || nj == 0.0 { 0.0 } else { dot / (ni.sqrt() * nj.sqrt()) }
}

/// Two frequent keywords that name different concepts, and how they meet in the collection.
pub(crate) struct Pair {
    pub i: usize,
    pub j: usize,
    pub observed: i64,
    pub expected: f64,
    pub similarity: f64,
}

/// Every pair of the top keywords frequent enough to judge, rare together or not.
pub(crate) fn all(ctx: &Ctx) -> Vec<Pair> {
    let net = &ctx.net;
    let n = net.labels.len().min(TOP_WORDS);
    let assoc = associations(ctx, n);
    let mut out = Vec::new();
    for i in (0..n).filter(|&i| !ctx.is_anchor(i)) {
        for j in (i + 1..n).filter(|&j| !ctx.is_anchor(j)) {
            let expected = (net.freq[i] * net.freq[j]) as f64 / net.years.len() as f64;
            if expected >= MIN_EXPECTED && !share_word(&net.labels[i], &net.labels[j]) {
                let observed = net.pairs.get(&(i, j)).copied().unwrap_or(0);
                out.push(Pair { i, j, observed, expected, similarity: context_similarity(&assoc, i, j) });
            }
        }
    }
    out
}

pub fn detect(ctx: &Ctx) -> Vec<Draft> {
    let net = &ctx.net;
    let n = net.labels.len().min(TOP_WORDS);
    let candidates = all(ctx)
        .into_iter()
        .map(|p| (p.i, p.j, p.observed, p.expected, p.observed as f64 / p.expected, p.similarity))
        .filter(|&(.., ratio, similarity)| ratio <= MAX_RATIO && similarity <= MAX_CONTEXT_SIMILARITY);
    let mut drafts: Vec<(f64, Draft, usize, usize)> = candidates
        .map(|(i, j, observed, expected, ratio, _)| {
            let union: Vec<usize> = net.docs[i].iter().chain(&net.docs[j]).copied().collect();
            let (fa, fb) = (net.freq[i], net.freq[j]);
            let parts = vec![
                part(tr!("Kebaruan", "Novelty"), 1.0 - ratio).because(tr!(
                    format!("muncul bersama {observed} kali, sedangkan perkiraannya sekitar {expected:.1}"),
                    format!("appear together {observed} times, against about {expected:.1} expected")
                )),
                part(tr!("Bukti", "Evidence"), expected / 10.0).because(tr!(
                    format!("kedua istilah banyak dibahas, masing-masing di {fa} dan {fb} dokumen"),
                    format!("both terms are common: {fa} and {fb} documents")
                )),
                part("Momentum", ctx.momentum(&union)).because(ctx.momentum_why(&union)),
            ];
            let s = score(&parts, &[0.5, 0.25, 0.25]);
            (s, draft(ctx, i, j, observed, expected, parts), i, j)
        })
        .collect();
    drafts.sort_by(|a, b| b.0.total_cmp(&a.0));

    let mut used = vec![0usize; n];
    let mut out = Vec::new();
    for (_, d, i, j) in drafts {
        if out.len() >= MAX_RESULTS {
            break;
        }
        if used[i] < MAX_PER_WORD && used[j] < MAX_PER_WORD {
            used[i] += 1;
            used[j] += 1;
            out.push(d);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn spots_variants_and_substitutes() {
        assert!(super::share_word("tuberculosis detection", "Tuberculosis diagnosis"));
        assert!(super::share_word("chest radiography", "chest X-ray images"));
        assert!(!super::share_word("deep learning", "cough sound"));
        // 0 and 1 share neighbours 2 and 3; 4 only meets 5, a word 0 never meets.
        let co = vec![
            vec![0.0, 0.0, 5.0, 4.0, 0.0, 0.0],
            vec![0.0, 0.0, 6.0, 3.0, 0.0, 0.0],
            vec![5.0, 6.0, 0.0, 0.0, 0.0, 0.0],
            vec![4.0, 3.0, 0.0, 0.0, 0.0, 0.0],
            vec![0.0, 0.0, 0.0, 0.0, 0.0, 7.0],
            vec![0.0, 0.0, 0.0, 0.0, 7.0, 0.0],
        ];
        assert!(super::context_similarity(&co, 0, 1) > 0.9);
        assert!(super::context_similarity(&co, 0, 4) < 0.1);
    }
}
