//! Live check of every AI feature against OpenAI on a copy of a real collection.
//! CELAH_DB names the copy, OPENAI_KEY the key: `cargo test --lib live_ai -- --ignored --nocapture`.

use crate::commands::{ai_screen, matrix_ai, review_draft, semantic};
use crate::db::{self, analysis_conn::AnalysisDb, matrix};
use crate::AppState;
use std::sync::Mutex;

fn state() -> (AppState, String) {
    let path = std::path::PathBuf::from(std::env::var("CELAH_DB").expect("CELAH_DB"));
    let key = std::env::var("OPENAI_KEY").expect("OPENAI_KEY");
    let conn = db::open(&path).unwrap();
    let analysis = AnalysisDb::open(&path).unwrap();
    let state = AppState {
        db: Mutex::new(conn), analysis: Mutex::new(analysis), db_path: Mutex::new(path.clone()),
        data_dir: path.parent().unwrap().to_path_buf(), pending_restore: Mutex::new(None), http: crate::http::client().unwrap(),
    };
    (state, key)
}

#[tokio::test]
#[ignore]
async fn every_ai_feature_on_real_data() {
    let (state, key) = state();
    let clock = std::time::Instant::now();
    let lap = || format!("{:.0}s", clock.elapsed().as_secs_f64());
    let criteria = "Include: studies that run machine learning on microcontrollers or low-power edge devices (TinyML), including model compression, quantization, hardware accelerators and TinyML applications, with experimental results. Exclude: cloud or server GPU only, narrative reviews without experiments, editorials, papers not about machine learning.";
    let r = ai_screen::suggest(&state, &key, criteria).await.unwrap();
    println!("SCREEN at {} suggested {} remaining {} error {:?}", lap(), r.suggested, r.remaining, r.error);
    {
        let conn = state.db.lock().unwrap();
        let mut stmt = conn.prepare("SELECT suggestion, COUNT(*) FROM screening_ai GROUP BY 1").unwrap();
        let dist: Vec<(String, i64)> = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
        println!("SCREEN distribution {dist:?}");
        let mut stmt = conn.prepare("SELECT p.title, a.suggestion, a.reason FROM screening_ai a JOIN papers p ON p.id = a.paper_id LIMIT 4").unwrap();
        for row in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))).unwrap() {
            let (t, s, why) = row.unwrap();
            println!("  [{s}] {} -- {why}", t.chars().take(70).collect::<String>());
        }
    }
    let m = matrix_ai::fill(&state, &key).await.unwrap();
    println!("MATRIX at {} filled {} remaining {} error {:?}", lap(), m.suggested, m.remaining, m.error);
    {
        let conn = state.db.lock().unwrap();
        let page = matrix::page(&conn, "", 0, 50).unwrap();
        if let Some(row) = page.rows.iter().find(|r| r.origin.contains(&"ai")) {
            println!("  {} ", row.title.chars().take(80).collect::<String>());
            for (c, (v, o)) in ["aim", "method", "data", "result", "limitation"].iter().zip(row.cells.iter().zip(row.origin)) {
                println!("    {c} [{o}]: {v}");
            }
        }
    }
    let mut total = 0;
    loop {
        let e = semantic::embed(&state, &key).await.unwrap();
        total += e.embedded;
        println!("EMBED at {} +{} remaining {} error {:?}", lap(), e.embedded, e.remaining, e.error);
        if e.remaining == 0 || e.error.is_some() || e.embedded == 0 { break; }
    }
    let topics = crate::commands::with_analysis(&state, |conn| {
        crate::analysis::semantic::compute(conn, db::embeddings::load(conn, crate::openai::EMBED_MODEL)?, 0, crate::analysis::current_year(conn)?)
    }).unwrap();
    println!("TOPICS {} docs embedded total {total}, {} topics in the filtered set", topics.documents, topics.topics.len());
    for t in &topics.topics {
        println!("  #{} size {} recent {:.0}% terms {:?}", t.id, t.size, t.recent_share * 100.0, t.terms);
    }
    for n in semantic::names(&state, &key, 0).await.unwrap() {
        println!("  NAME #{} {} -- {}", n.id, n.name, n.summary);
    }
    let d = review_draft::draft(&state, &key, 0, 0).await.unwrap();
    println!("DRAFT at {} {} paragraphs, {} references", lap(), d.paragraphs.len(), d.references.len());
    for p in &d.paragraphs { println!("  > {p}"); }
    for r in &d.references { println!("  - {r}"); }
    assert!(r.suggested > 0 && m.suggested > 0 && !topics.topics.is_empty() && !d.paragraphs.is_empty());
}
