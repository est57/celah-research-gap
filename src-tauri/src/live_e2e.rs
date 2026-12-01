//! End-to-end check on live data: Crossref search, OpenAlex completion, then the
//! keyword analyses, the gap list and the matrix. Run with `cargo test --lib live_e2e -- --ignored`.

#[tokio::test]
#[ignore]
async fn crossref_collection_feeds_every_keyword_analysis() {
    use crate::db::{insert::insert_many, matrix, meta_fill, open_memory};
    let client = crate::http::client().unwrap();
    let q = crate::search::SearchQuery { text: "tuberculosis cough sound deep learning".into(), year_from: 2015, year_to: 2025, doc_type: None, max_results: 150 };
    let papers = crate::crossref::search(&client, &q).await.unwrap();
    let mut conn = open_memory();
    insert_many(&mut conn, &papers, "Crossref").unwrap();
    let kw = |c: &rusqlite::Connection| -> i64 { c.query_row("SELECT COUNT(NULLIF(keywords, '')) FROM papers", [], |r| r.get(0)).unwrap() };
    let total: i64 = conn.query_row("SELECT COUNT(*) FROM papers", [], |r| r.get(0)).unwrap();
    let before = kw(&conn);
    let mut gained = 0;
    loop {
        let todo = meta_fill::pending(&conn, 1000).unwrap();
        if todo.is_empty() { break; }
        let all: Vec<(String, i64)> = todo.into_iter().collect();
        for chunk in all.chunks(50) {
            let dois: Vec<String> = chunk.iter().map(|(d, _)| d.clone()).collect();
            let found = crate::openalex::lookup::by_doi(&client, &dois, None).await.unwrap();
            gained += meta_fill::save(&mut conn, &chunk.iter().cloned().collect(), &found).unwrap();
        }
    }
    let p = crate::analysis::conceptual::ConceptualParams { field: "auto".into(), words: 250, min_cluster_freq: 5, labels: 3, trend_min_freq: 5 };
    let c = crate::analysis::conceptual::compute(&conn, &p).unwrap();
    let gaps = crate::analysis::gaps::compute(&conn).unwrap();
    let m = matrix::page(&conn, "", 0, 50).unwrap();
    let drafted = m.rows.iter().filter(|r| r.cells.iter().any(|x| !x.is_empty())).count();
    println!("docs {total}, keywords before {before}, after {}, gained {gained}", kw(&conn));
    println!("field {}, themes {}, gaps {}, matrix rows {} ({} drafted)", c.field, c.map.themes.len(), gaps.gaps.len(), m.rows.len(), drafted);
    for g in gaps.gaps.iter().take(3) {
        println!("gap {:.2} {} | {}", g.score, g.title, g.parts.iter().map(|p| format!("{} {:.2} ({})", p.label, p.value, p.why)).collect::<Vec<_>>().join("; "));
    }
    assert!(total > 50 && !c.map.themes.is_empty() && !gaps.gaps.is_empty());
}

#[tokio::test]
#[ignore]
async fn combined_sources_merge_their_duplicates() {
    use crate::db::{insert::insert_many, open_memory};
    let client = crate::http::client().unwrap();
    let q = crate::search::SearchQuery { text: "tuberculosis cough audio".into(), year_from: 2018, year_to: 2025, doc_type: None, max_results: 100 };
    let (oa, pm) = tokio::join!(crate::openalex::search(&client, &q, None), crate::pubmed::search(&client, &q, None));
    let (oa, pm) = (oa.unwrap(), pm.unwrap());
    let mut conn = open_memory();
    let a = insert_many(&mut conn, &oa, "OpenAlex").unwrap();
    let b = insert_many(&mut conn, &pm, "PubMed").unwrap();
    let total: i64 = conn.query_row("SELECT COUNT(*) FROM papers", [], |r| r.get(0)).unwrap();
    println!("openalex {} -> {a:?}, pubmed {} -> {b:?}, unique {total}", oa.len(), pm.len());
    assert_eq!(total as usize, a.0 + b.0);
    assert!(b.1 > 0, "PubMed records already found in OpenAlex merge");
}

/// Forecast on a copy of a real collection: CELAH_DB=... cargo test --lib live_e2e::forecast -- --ignored --nocapture
#[test]
#[ignore]
fn forecast_on_real_data() {
    let conn = crate::db::open(std::path::Path::new(&std::env::var("CELAH_DB").expect("CELAH_DB"))).unwrap();
    let f = crate::analysis::forecast::from_conn(&conn).unwrap();
    println!("FORECAST {}-{} totals {:?}", f.from, f.to, f.totals);
    for k in f.keywords.iter().take(12).chain(f.keywords.iter().rev().take(4)) {
        println!("  {:<38} {:>8} docs {:>4} growth {:>5.0}% cite x{:.1} counts {:?} next {:.1}% [{:.1}-{:.1}]",
            k.label, k.status, k.documents, k.growth * 100.0, k.citation_ratio, k.counts, k.next[0].share * 100.0, k.next[0].low * 100.0, k.next[0].high * 100.0);
    }
}

/// Gap keys must not change between runs on the same data (reviews are stored by key).
#[test]
#[ignore]
fn gaps_are_the_same_on_every_run() {
    let conn = crate::db::open(std::path::Path::new(&std::env::var("CELAH_DB").expect("CELAH_DB"))).unwrap();
    let keys = || crate::analysis::gaps::compute(&conn).unwrap().gaps.into_iter().map(|g| (g.key, g.title)).collect::<Vec<_>>();
    let first = keys();
    for _ in 0..4 { assert_eq!(keys(), first); }
    println!("STABLE {} gaps", first.len());
}
