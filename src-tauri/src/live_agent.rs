//! Live check of the research agent on a copy of a real collection (see live_ai for setup).

use crate::live_ai::state;

/// The research agent end to end: a question that needs several tools, then an approval.
#[tokio::test]
#[ignore]
async fn agent_on_real_data() {
    let (state, key) = state();
    let mut run = crate::agent::Run { id: "test".into(), ..Default::default() };
    let q = std::env::var("AGENT_Q").unwrap_or_else(|_| "Celah riset mana di koleksi saya yang paling layak untuk skripsi? Periksa dua kandidat teratas secara mendalam dan beri rekomendasi.".into());
    run.input.push(serde_json::json!({ "role": "user", "content": q }));
    let clock = std::time::Instant::now();
    crate::agent::drive(None, &state, &key, &mut run).await.unwrap();
    for s in &run.steps { println!("STEP [{}] {} | {}", s.status, s.label, s.summary); }
    if let Some(p) = &run.pending { println!("PENDING {} {}", p.tool, p.arguments); }
    if run.pending.is_some() && std::env::var("AGENT_APPROVE").is_ok() {
        crate::agent::decide(None, &state, &key, &mut run, true).await.unwrap();
        for s in &run.steps { println!("AFTER [{}] {} | {}", s.status, s.label, s.summary); }
    }
    println!("ERROR {:?}", run.error);
    println!("ANSWER after {:.0}s\n{}", clock.elapsed().as_secs_f64(), run.answer.clone().unwrap_or_default());
}

/// Replication package and AI usage on a copy of a real collection.
#[test]
#[ignore]
fn replication_package_on_real_data() {
    let path = std::path::PathBuf::from(std::env::var("CELAH_DB").expect("CELAH_DB"));
    let conn = crate::db::open(&path).unwrap();
    let mut analysis = crate::db::analysis_conn::AnalysisDb::open(&path).unwrap();
    let bytes = crate::export::replication::build(&conn, analysis.prepare().unwrap(), "TinyML").unwrap();
    std::fs::write(std::env::var("OUT").expect("OUT"), &bytes).unwrap();
    let u = crate::db::ai_usage::usage(&conn).unwrap();
    println!("PACKAGE {} bytes\nMETHODS {}", bytes.len(), crate::report::ai_methods::paragraph(&u, "0.1.6"));
}
