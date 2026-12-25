use crate::db::{self, analysis_conn::AnalysisDb, insert::insert_many, papers::NewPaper};
use std::io::Read;

#[test]
fn package_holds_every_file_and_the_analysed_ids() {
    let path = std::env::temp_dir().join(format!("celah-repl-{}.sqlite", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut conn = db::open(&path).unwrap();
    let p = |id: &str| NewPaper { ext_id: id.into(), title: format!("=cmd {id}"), year: Some(2024), keywords: Some("tinyml; cough".into()), ..Default::default() };
    insert_many(&mut conn, &[p("a"), p("b")], "Test").unwrap();
    let mut analysis = AnalysisDb::open(&path).unwrap();
    let bytes = super::replication::build(&conn, analysis.prepare().unwrap(), "Uji").unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let names: Vec<String> = (0..zip.len()).map(|i| zip.by_index(i).unwrap().name().unwrap().to_string()).collect();
    for f in ["manifest.json", "searches.csv", "screening.csv", "dual_screening.csv", "pdf_ai_readings.csv", "analysed_ids.csv", "gaps.json", "methods_ai.txt", "agent_steps.csv"] {
        assert!(names.iter().any(|n| n.ends_with(f)), "{f} missing: {names:?}");
    }
    let mut ids = String::new();
    zip.by_name("celah-replikasi/analysed_ids.csv").unwrap().read_to_string(&mut ids).unwrap();
    assert_eq!(ids.lines().count(), 3);
    let mut screening = String::new();
    zip.by_name("celah-replikasi/screening.csv").unwrap().read_to_string(&mut screening).unwrap();
    assert!(screening.contains("'=cmd a"), "formula-like titles are neutralised");
    let _ = std::fs::remove_file(&path);
}
