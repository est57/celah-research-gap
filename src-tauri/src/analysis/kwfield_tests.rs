use super::kwfield::{best_field, Field};
use crate::db::{insert::insert_many, open_memory, papers::NewPaper};

/// Crossref-like records: titles and abstracts, no keywords at all.
fn bare(id: usize, year: i32, title: &str, abstract_text: &str) -> NewPaper {
    NewPaper { ext_id: format!("c{id}"), title: title.into(), year: Some(year), abstract_text: Some(abstract_text.into()), ..Default::default() }
}

fn collection() -> rusqlite::Connection {
    let mut conn = open_memory();
    let mut items = Vec::new();
    for i in 0..8 {
        items.push(bare(i, 2017 + i as i32 % 3, "Deep learning for chest x-ray screening", "A convolutional network reads chest x-ray images."));
        items.push(bare(100 + i, 2023 + i as i32 % 2, "Cough sound analysis on smartphone audio", "Smartphone audio recordings of cough sound are classified."));
    }
    insert_many(&mut conn, &items, "Crossref").unwrap();
    conn
}

#[test]
fn falls_back_to_title_terms_without_keywords() {
    let conn = collection();
    assert_eq!(best_field(&conn).unwrap(), Field::TitleTerms);
    let terms: Vec<String> = Field::TitleTerms.terms(Some("Neural networks for cough\nCough sound data")).into_iter().map(|(k, _)| k).collect();
    assert!(terms.contains(&"neural network".to_string()), "plurals fold: {terms:?}");
    assert!(terms.contains(&"cough sound".to_string()), "abstract phrases count");
}

#[test]
fn keyword_analyses_work_on_a_collection_without_keywords() {
    let conn = collection();
    let p = super::conceptual::ConceptualParams { field: "auto".into(), words: 50, min_cluster_freq: 5, labels: 3, trend_min_freq: 5 };
    let c = super::conceptual::compute(&conn, &p).unwrap();
    assert!(c.map.themes.len() >= 2, "thematic map has themes");
    assert!(c.map.themes.iter().any(|t| t.quadrant == "niche" || t.quadrant == "emerging"));
    let gaps = super::gaps::compute(&conn).unwrap();
    assert!(!gaps.gaps.is_empty(), "the gap search finds candidates");
}
