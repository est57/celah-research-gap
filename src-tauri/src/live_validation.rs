//! Retrospective validation (temporal holdout): Celah sees only papers up to a cutoff year,
//! running as if it were the following year, and the gaps it finds are compared with the
//! papers of the next years. Controls are keyword pairs that were equally rare together in
//! the training years, with a similar expected co-occurrence, but were not chosen as gaps.
//! CELAH_DB=copy CUTOFF=2018 TEST_YEARS=3 cargo test --lib live_validation -- --ignored --nocapture

use crate::analysis::{cooccur, gaps, YEAR_OVERRIDE};
use crate::verify::{mentions, tokens};
use rusqlite::Connection;

struct Doc { year: i32, toks: Vec<String> }

fn docs(conn: &Connection) -> Vec<Doc> {
    let mut stmt = conn.prepare("SELECT year, title || ' ' || COALESCE(abstract, '') || ' ' || COALESCE(keywords, '') || ' ' || COALESCE(keywords_plus, '') FROM papers WHERE year IS NOT NULL").unwrap();
    stmt.query_map([], |r| Ok(Doc { year: r.get(0)?, toks: tokens(&r.get::<_, String>(1)?) })).unwrap().map(Result::unwrap).collect()
}

/// Taken up later: at least 3 test papers with both terms and a larger share than before.
fn taken_up(train: &[&Doc], test: &[&Doc], a: &str, b: &str) -> bool {
    let hit = |d: &&&Doc| mentions(&d.toks, a) && mentions(&d.toks, b);
    let (tr, te) = (train.iter().filter(hit).count(), test.iter().filter(hit).count());
    te >= 3 && te as f64 / test.len().max(1) as f64 > tr as f64 / train.len().max(1) as f64
}

#[test]
#[ignore]
fn temporal_holdout_validation() {
    let src = std::env::var("CELAH_DB").expect("CELAH_DB");
    let field = std::path::Path::new(&src).file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
    let cutoff: i32 = std::env::var("CUTOFF").ok().and_then(|c| c.parse().ok()).unwrap_or(2018);
    let span: i32 = std::env::var("TEST_YEARS").ok().and_then(|c| c.parse().ok()).unwrap_or(3);
    let full = crate::db::open(std::path::Path::new(&src)).unwrap();
    let all = docs(&full);
    let train_docs: Vec<&Doc> = all.iter().filter(|d| d.year <= cutoff).collect();
    let test_docs: Vec<&Doc> = all.iter().filter(|d| d.year > cutoff && d.year <= cutoff + span).collect();
    let train_path = std::env::temp_dir().join(format!("celah-train-{field}-{cutoff}.sqlite"));
    let _ = std::fs::remove_file(&train_path);
    full.execute("VACUUM INTO ?1", [train_path.to_str().unwrap()]).unwrap();
    let train = crate::db::open(&train_path).unwrap();
    train.execute("DELETE FROM collection_filter", []).ok();
    train.execute("DELETE FROM papers WHERE year IS NULL OR year > ?1", [cutoff]).unwrap();
    YEAR_OVERRIDE.with(|y| y.set(Some(cutoff + 1)));
    let list = gaps::compute(&train).unwrap();
    let net = cooccur::build(&train, cooccur::best_field(&train).unwrap(), 250).unwrap();
    YEAR_OVERRIDE.with(|y| y.set(None));
    let anchor = |t: &str| list.anchors.iter().any(|a| a.0.eq_ignore_ascii_case(t));
    let index = |t: &str| net.labels.iter().position(|l| l.eq_ignore_ascii_case(t));
    let n_docs = net.years.len() as f64;
    let expected = |i: usize, j: usize| (net.freq[i] * net.freq[j]) as f64 / n_docs;

    // Every rare pair of the 60 most frequent keywords, as the pair detector sees them.
    let n = net.labels.len().min(60);
    let mut pool: Vec<(usize, usize, f64)> = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            let e = expected(i, j);
            let observed = net.pairs.get(&(i, j)).copied().unwrap_or(0) as f64;
            if e >= 3.0 && observed <= 0.35 * e && !anchor(&net.labels[i]) && !anchor(&net.labels[j]) { pool.push((i, j, e)); }
        }
    }
    let (mut gaps_n, mut hits, mut matched_sum, mut matched_n) = (0, 0, 0.0, 0);
    let mut chosen: Vec<(usize, usize)> = Vec::new();
    for g in &list.gaps {
        let topics: Vec<&String> = g.terms.iter().filter(|t| !anchor(t)).collect();
        if topics.len() < 2 || format!("{:?}", g.kind) == "Explicit" { continue; }
        let (a, b) = (topics[0].as_str(), topics[1].as_str());
        let up = taken_up(&train_docs, &test_docs, a, b);
        gaps_n += 1;
        hits += usize::from(up);
        if let (Some(i), Some(j)) = (index(a), index(b)) { chosen.push((i.min(j), i.max(j))); }
        // Matched controls: pool pairs whose expected co-occurrence is within a factor of 2.
        let e = match (index(a), index(b)) { (Some(i), Some(j)) => expected(i, j), _ => f64::NAN };
        let peers: Vec<&(usize, usize, f64)> = pool.iter().filter(|p| e.is_nan() || (p.2 >= e / 2.0 && p.2 <= e * 2.0)).collect();
        let rate = peers.iter().filter(|p| taken_up(&train_docs, &test_docs, &net.labels[p.0], &net.labels[p.1])).count() as f64 / peers.len().max(1) as f64;
        if !peers.is_empty() { matched_sum += rate; matched_n += 1; }
        println!("  GAP {:<10} {:.2} [{a} x {b}] {} (matched controls {} at {:.0}%)", format!("{:?}", g.kind), g.score, if up { "TAKEN UP" } else { "-" }, peers.len(), rate * 100.0);
    }
    let controls: Vec<&(usize, usize, f64)> = pool.iter().filter(|p| !chosen.contains(&(p.0, p.1))).collect();
    let control_hits = controls.iter().filter(|p| taken_up(&train_docs, &test_docs, &net.labels[p.0], &net.labels[p.1])).count();
    println!("ROW\t{field}\t{cutoff}\t{}\t{}\t{gaps_n}\t{hits}\t{}\t{control_hits}\t{:.4}\t{matched_n}\t{}", train_docs.len(), test_docs.len(), controls.len(),
        if matched_n > 0 { matched_sum / matched_n as f64 } else { f64::NAN }, list.anchors.iter().map(|a| a.0.as_str()).collect::<Vec<_>>().join("|"));
    let _ = std::fs::remove_file(&train_path);
}
