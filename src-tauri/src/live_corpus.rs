//! Builds the validation corpora: for each field a broad OpenAlex query, 250 records per
//! publication year from 2012 to 2025, stored in its own Celah database.
//! CORPUS_DIR=dir cargo test --lib live_corpus -- --ignored --nocapture

/// Exact phrases, so homonyms ("edge detection", graph "edges") stay out of the corpus.
const FIELDS: [(&str, &str); 5] = [
    ("kesehatan_tuberkulosis", "tuberculosis"),
    ("teknik_edge_computing", "\"edge computing\""),
    ("pertanian_presisi", "\"precision agriculture\" OR \"precision farming\""),
    ("pendidikan_daring", "\"online learning\" AND (students OR course OR education)"),
    ("sosial_literasi_keuangan", "\"financial literacy\""),
];
const PER_YEAR: u32 = 250;

#[tokio::test]
#[ignore]
async fn build_validation_corpora() {
    let dir = std::path::PathBuf::from(std::env::var("CORPUS_DIR").expect("CORPUS_DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let client = crate::http::client().unwrap();
    // A free OpenAlex key avoids the small shared daily quota.
    let key = std::env::var("OPENALEX_KEY").ok().filter(|k| !k.is_empty());
    for (name, query) in FIELDS {
        let path = dir.join(format!("{name}.sqlite"));
        if path.exists() { println!("SKIP {name} (exists)"); continue; }
        let mut conn = crate::db::open(&path).unwrap();
        let mut total = 0;
        for year in 2012..=2025 {
            let q = crate::search::SearchQuery { text: query.into(), year_from: year, year_to: year, doc_type: None, max_results: PER_YEAR };
            let mut tries = 0;
            let found = loop {
                match crate::openalex::search(&client, &q, key.as_deref()).await {
                    Ok(f) => break f,
                    Err(e) if tries < 12 => { tries += 1; eprintln!("retry {name} {year}: {e}"); tokio::time::sleep(std::time::Duration::from_secs(60)).await; }
                    Err(e) => panic!("{name} {year}: {e}"),
                }
            };
            let (inserted, _) = crate::db::insert::insert_many(&mut conn, &found, "OpenAlex").unwrap();
            total += inserted;
            crate::http::pause(300).await;
        }
        let kw: i64 = conn.query_row("SELECT COUNT(NULLIF(keywords, '')) FROM papers", [], |r| r.get(0)).unwrap();
        println!("FIELD {name} \"{query}\": {total} documents, {kw} with keywords");
    }
}
