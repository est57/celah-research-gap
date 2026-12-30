use super::{compute, lookup::Lookup, model::Kind};
use crate::db::facets::{axes, save_axis, save_gap, Value};
use crate::db::{insert::insert_many, open_memory, papers::NewPaper, reviews};
use crate::report::{build, ReportParams};

#[test]
fn a_saved_cell_becomes_a_gap_with_its_documents_and_reaches_the_report() {
    let mut conn = open_memory();
    let text = |i: usize| match i { 0..=9 => "A survey of students.", 10..=18 => "An experiment with patients.", 19 => "A survey with patients.", _ => "Silent." };
    let papers: Vec<_> = (0..24).map(|i| NewPaper { ext_id: format!("p{i}"), title: format!("Paper {i}"), year: Some(2024), cited_by: i as i64, abstract_text: Some(text(i).into()), ..Default::default() }).collect();
    insert_many(&mut conn, &papers, "Test").unwrap();
    let v = |name: &str, term: &str| Value { name: name.into(), terms: vec![term.into()], ..Default::default() };
    save_axis(&mut conn, None, "Metode", "terms", &[v("Survei", "survey*"), v("Eksperimen", "experiment*")]).unwrap();
    save_axis(&mut conn, None, "Partisipan", "terms", &[v("Pelajar", "student*"), v("Pasien", "patient*")]).unwrap();
    let list = axes(&conn).unwrap();
    let key = save_gap(&conn, list[0].values[0].id.unwrap(), list[1].values[1].id.unwrap(), "health, care").unwrap();

    let gaps = compute(&conn).unwrap();
    let gap = gaps.gaps.iter().find(|g| g.kind == Kind::Evidence).expect("the saved cell is listed");
    assert_eq!((gap.key.as_str(), gap.terms.as_slice()), (key.as_str(), ["Survei", "Pasien", "health"].map(String::from).as_slice()));
    assert!(gap.statement.contains("1 dokumen") && gap.statement.contains("5,5"), "{}", gap.statement);
    let roles = |r: &str| gap.evidence.iter().filter(|e| e.role == r).count();
    assert_eq!((roles("hampir menjawab"), roles("konteks")), (1, 4));
    assert_eq!(gap.words, ["survey*", "patient*"], "documents are found by the terms, not by the category names");
    let lookup = Lookup::of(&conn, gap).unwrap();
    assert!(lookup.matches("Health survey", Some("Patients took part."), &[]) && !lookup.matches("Survei Pasien health", None, &[]));

    reviews::set(&conn, &key, "accepted", "", &gap.title).unwrap();
    let report = build(&conn, &ReportParams { style: "apa".into(), language: "id".into(), include_verification: false, refs_per_gap: 5 }).unwrap();
    assert!(report.paragraphs[0].text.contains("\"Survei\" dan \"Pasien\""), "{}", report.paragraphs[0].text);

    // Deleting the category takes the gap with it; the review stays.
    save_axis(&mut conn, Some(list[1].id), "Partisipan", "terms", &[list[1].values[0].clone(), v("Guru", "teacher*")]).unwrap();
    assert!(compute(&conn).unwrap().gaps.iter().all(|g| g.kind != Kind::Evidence));
    assert!(reviews::all(&conn).unwrap().contains_key(&key));
}
