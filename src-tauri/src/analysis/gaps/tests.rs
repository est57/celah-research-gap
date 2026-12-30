use super::model::Kind;
use crate::db::{insert::insert_many, open_memory, papers::NewPaper, reviews};

fn paper(id: usize, year: i32, kw: &str, abstract_text: Option<&str>) -> NewPaper {
    NewPaper {
        ext_id: format!("p{id}"),
        title: format!("Paper {id}"),
        year: Some(year),
        cited_by: id as i64 % 7,
        keywords: Some(kw.into()),
        abstract_text: abstract_text.map(Into::into),
        ..Default::default()
    }
}

fn collection() -> Vec<NewPaper> {
    let mut items = Vec::new();
    for i in 0..30 {
        items.push(paper(i, 2016 + (i % 6) as i32, "deep learning; chest x-ray; cnn", None));
        items.push(paper(100 + i, 2017 + (i % 5) as i32, "cough sound; audio; triage", None));
    }
    for i in 0..4 {
        let text = "Audio models look promising. Robustness to smartphone noise remains unclear.";
        items.push(paper(200 + i, 2024, "cough sound; smartphone", Some(text)));
    }
    items
}

#[test]
fn every_gap_has_evidence_and_a_valid_score() {
    let mut conn = open_memory();
    insert_many(&mut conn, &collection(), "Test").unwrap();
    let list = super::compute(&conn).unwrap();
    assert!(!list.gaps.is_empty());
    for g in &list.gaps {
        assert!(!g.evidence.is_empty(), "{} has no evidence", g.key);
        assert!((0.0..=1.0).contains(&g.score));
        assert!(g.key.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | ':')));
    }
    let matrix = list.gaps.iter().find(|g| g.kind == Kind::Matrix).expect("deep learning and cough sound never meet");
    assert!(matrix.statement.contains("0 dokumen"));
    let explicit = list.gaps.iter().find(|g| g.kind == Kind::Explicit).expect("four abstracts say remains unclear");
    assert!(explicit.evidence.iter().all(|e| e.quote.as_deref().is_some_and(|q| q.contains("remains unclear"))));
}

#[test]
fn quotes_from_an_attached_pdf_come_first_with_their_page() {
    use crate::{db::pdf_quotes, fulltext::Quote};
    let mut conn = open_memory();
    insert_many(&mut conn, &collection(), "Test").unwrap();
    let id = |conn: &rusqlite::Connection, ext: &str| conn.query_row("SELECT id FROM papers WHERE ext_id = ?1", [ext], |r| r.get::<_, i64>(0)).unwrap();
    let with_abstract = id(&conn, "p203");
    let quote = Quote { page: 7, kind: "gap", text: "Future work should record cough sound in noisy clinics.".into() };
    pdf_quotes::save(&mut conn, with_abstract, "a.pdf", 9, true, std::slice::from_ref(&quote)).unwrap();
    // Every "deep learning" document gets a PDF; half of them never name the terms of a gap.
    for i in 0..30 {
        let doc = id(&conn, &format!("p{i}"));
        let own = Quote { page: 3, kind: "limitation", text: "We note a limitation of deep learning, chest x-ray reading and cnn here.".into() };
        let other = Quote { page: 4, kind: "gap", text: "Further studies should include rural hospitals.".into() };
        pdf_quotes::save(&mut conn, doc, "b.pdf", 5, true, if i % 2 == 0 { std::slice::from_ref(&other) } else { std::slice::from_ref(&own) }).unwrap();
    }
    let list = super::compute(&conn).unwrap();
    let explicit = list.gaps.iter().find(|g| g.kind == Kind::Explicit).unwrap();
    assert_eq!((explicit.evidence[0].paper_id, explicit.evidence[0].page), (with_abstract, Some(7)));
    assert_eq!(explicit.evidence[0].quote.as_deref(), Some(quote.text.as_str()));
    assert!(explicit.evidence[1..].iter().all(|e| e.page.is_none() && e.quote.is_some()), "the others quote their abstract");
    let matrix = list.gaps.iter().find(|g| g.kind == Kind::Matrix).unwrap();
    assert!(matrix.evidence.iter().any(|e| e.page == Some(3)), "a limitation naming the gap's term supports it");
    let all = || list.gaps.iter().flat_map(|g| &g.evidence);
    assert!(all().all(|e| e.quote.is_none() || e.author_note.is_none()), "never both");
    let notes: Vec<_> = all().filter_map(|e| e.author_note.as_ref()).collect();
    assert!(!notes.is_empty() && notes.iter().all(|n| n.page == Some(4)), "only suggestions, not limitations");
}

#[test]
fn review_status_survives_recomputation() {
    let mut conn = open_memory();
    insert_many(&mut conn, &collection(), "Test").unwrap();
    let key = super::compute(&conn).unwrap().gaps[0].key.clone();
    reviews::set(&conn, &key, "accepted", "cek dataset lokal", "").unwrap();
    let again = super::compute(&conn).unwrap();
    let g = again.gaps.iter().find(|g| g.key == key).unwrap();
    assert_eq!((g.status.as_str(), g.note.as_str()), ("accepted", "cek dataset lokal"));
}

#[test]
fn empty_collection_has_no_gaps() {
    let conn = open_memory();
    assert!(super::compute(&conn).unwrap().gaps.is_empty());
}

/// Every document carries the search term and most share a few common keywords, as in a real
/// one-topic collection. Until 0.1.14 that made all keywords look like synonyms.
#[test]
fn rare_pairs_are_found_in_a_one_topic_collection_but_synonyms_are_not() {
    let mut conn = open_memory();
    let mut items = Vec::new();
    for i in 0..40 {
        let common = if i % 3 == 0 { "" } else { "; diagnosis" };
        items.push(paper(i, 2018 + (i % 5) as i32, &format!("tuberculosis; cough sound; audio{common}"), None));
        // One concept under two names that authors never use together.
        let name = if i % 2 == 0 { "radiograph" } else { "roentgen image" };
        items.push(paper(100 + i, 2018 + (i % 5) as i32, &format!("tuberculosis; {name}; neural network; lesion{common}"), None));
    }
    insert_many(&mut conn, &items, "Test").unwrap();
    let list = super::compute(&conn).unwrap();
    let pairs: Vec<&[String]> = list.gaps.iter().filter(|g| g.kind == Kind::Matrix).map(|g| &g.terms[..2]).collect();
    let has = |a: &str, b: &str| pairs.iter().any(|t| t.contains(&a.to_string()) && t.contains(&b.to_string()));
    assert!(!pairs.is_empty(), "the two groups never meet");
    assert!(!has("radiograph", "roentgen image"), "one concept under two names is no gap");
    assert!(pairs.iter().all(|t| !t.contains(&"tuberculosis".to_string())), "the search term forms no gap");
}
