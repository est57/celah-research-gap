use super::*;
use crate::db::facets::{axes, save_axis, set_entry, Value};
use crate::db::{insert::insert_many, open_memory, papers::NewPaper};
use templates::{apply, list};

fn paper(i: usize, text: &str, countries: &[&str]) -> NewPaper {
    NewPaper { ext_id: format!("p{i}"), title: format!("Paper {i}"), cited_by: i as i64, abstract_text: Some(text.into()), countries: countries.iter().map(|c| c.to_string()).collect(), ..Default::default() }
}

/// 20 surveys of students, 20 experiments with patients, and `unread` that say neither.
pub(super) fn setup(unread: usize) -> (Connection, i64, i64) {
    let mut conn = open_memory();
    let texts = (0..20).map(|_| "A survey of students.").chain((0..20).map(|_| "An experiment with patients.")).chain((0..unread).map(|_| "Nothing said."));
    let papers: Vec<_> = texts.enumerate().map(|(i, t)| paper(i, t, &["KE"])).collect();
    insert_many(&mut conn, &papers, "Test").unwrap();
    let v = |name: &str, term: &str| Value { name: name.into(), terms: vec![term.into()], ..Default::default() };
    let a = save_axis(&mut conn, None, "Method", "terms", &[v("Survey", "survey*"), v("Experiment", "experiment*")]).unwrap();
    let b = save_axis(&mut conn, None, "People", "terms", &[v("Students", "students"), v("Patients", "patients"), v("Farmers", "farmers")]).unwrap();
    (conn, a, b)
}

#[test]
fn judges_a_cell_against_its_row_and_column() {
    let (conn, a, b) = setup(10);
    let m = compute(&conn, a, b, None).unwrap();
    assert_eq!((m.documents, m.both, m.enough), (50, 40, true));
    let c = |r: usize, k: usize| (m.cells[r][k].observed, m.cells[r][k].expected, m.cells[r][k].state);
    assert_eq!(c(0, 0), (20, 10.0, State::Filled));
    assert_eq!(c(0, 1), (0, 10.0, State::Candidate));
    assert_eq!(c(0, 2), (0, 0.0, State::Unsure), "nobody studies farmers, so nothing was expected");
    assert!(compute(&conn, a, a, None).is_err() && compute(&conn, a, 99, None).is_err());
}

#[test]
fn names_no_candidate_while_most_documents_are_unread() {
    let (mut conn, a, b) = setup(40);
    let m = compute(&conn, a, b, None).unwrap();
    assert!(!m.enough && m.cells[0][1].state == State::Pending);
    let unread = documents(&conn, a, b, None, Pick::Unread, 0).unwrap();
    assert_eq!((unread.total, unread.docs.len(), unread.docs[0].places[0].origin), (40, 25, ""));
    // Reading them by hand closes the gap: surveys do cover patients.
    let axis = axes(&conn).unwrap();
    let id = |x: usize, v: usize| axis[x].values[v].id.unwrap();
    for d in &unread.docs {
        set_entry(&mut conn, d.paper_id, a, &[id(0, 0)]).unwrap();
        set_entry(&mut conn, d.paper_id, b, &[id(1, 1)]).unwrap();
    }
    let m = compute(&conn, a, b, None).unwrap();
    assert!(m.enough && m.cells[0][1].observed == 25 && m.cells[0][1].state == State::Filled);
    let cell = documents(&conn, a, b, None, Pick::Cell { row: id(0, 0), col: id(1, 1) }, 0).unwrap();
    assert_eq!((cell.total, cell.docs[0].places[0].origin), (25, "user"));
    let first = documents(&conn, a, b, None, Pick::Cell { row: id(0, 0), col: id(1, 0) }, 0).unwrap();
    assert_eq!((first.docs[0].places[0].terms.as_slice(), first.docs[0].places[0].origin), (["survey".to_string()].as_slice(), "text"));
}

#[test]
fn every_template_fits_the_limits_in_both_languages_and_adds_no_axis_twice() {
    for english in [false, true] {
        crate::lang::with_english(english, || {
            for t in list() {
                let mut conn = open_memory();
                insert_many(&mut conn, &[paper(1, "A study in Japan.", &["KE"]), paper(2, "No place.", &["KE"])], "Test").unwrap();
                assert!(apply(&mut conn, &[], "x").is_err());
                let added = with_same(&mut conn, t.id);
                assert_eq!(added, t.axes.len(), "{}", t.id);
                assert_eq!(with_same(&mut conn, t.id), 0);
                if let Some(place) = axes(&conn).unwrap().iter().find(|a| a.kind == "country") {
                    let names: Vec<&str> = place.values.iter().map(|v| v.code.as_deref().unwrap()).collect();
                    assert_eq!(names, if english { vec!["JP", "KE"] } else { vec!["JP", "KE", "ID"] }, "named places before authors' ones");
                }
            }
        });
    }
}

/// Applies a template with the countries read from the collection, as the command does.
fn with_same(conn: &mut Connection, id: &str) -> usize {
    let countries = templates::countries(conn).unwrap();
    apply(conn, &countries, id).unwrap()
}

#[test]
fn reads_what_the_interface_sends() {
    let cell: Pick = serde_json::from_str(r#"{"kind":"cell","row":1,"col":2}"#).unwrap();
    assert!(matches!(cell, Pick::Cell { row: 1, col: 2 }));
    assert!(matches!(serde_json::from_str(r#"{"kind":"unread"}"#).unwrap(), Pick::Unread));
    let v: Value = serde_json::from_str(r#"{"id":null,"name":"Survei","code":null,"terms":["survei"]}"#).unwrap();
    assert_eq!((v.id, v.terms.len()), (None, 1));
    let (conn, a, b) = setup(1);
    let map = serde_json::to_value(compute(&conn, a, b, None).unwrap()).unwrap();
    assert_eq!((&map["onRows"], &map["minCoverage"], &map["cells"][0][1]["state"]), (&40.into(), &0.6.into(), &"candidate".into()));
}

#[test]
fn a_document_checked_and_found_silent_is_read_but_weighs_nothing() {
    let (mut conn, a, b) = setup(40);
    for d in documents(&conn, a, b, None, Pick::Unread, 0).unwrap().docs {
        set_entry(&mut conn, d.paper_id, a, &[]).unwrap();
        set_entry(&mut conn, d.paper_id, b, &[]).unwrap();
    }
    let m = compute(&conn, a, b, None).unwrap();
    assert_eq!((m.both, m.enough, m.cells[0][1].expected, m.cells[0][1].state), (65, true, 10.0, State::Candidate));
    assert_eq!(documents(&conn, a, b, None, Pick::Unread, 0).unwrap().total, 15);
}

#[test]
fn a_rare_cell_that_chance_explains_is_left_unjudged() {
    // 12 of 40 documents are surveys and 10 are on patients: 3 shared are expected.
    let state = |shared: usize| {
        let mut conn = open_memory();
        let texts = (0..40).map(|i| match i {
            _ if i < shared => "A survey with patients.",
            _ if i < 12 => "A survey of students.",
            _ if i < 22 - shared => "An experiment with patients.",
            _ => "An experiment with students.",
        });
        insert_many(&mut conn, &texts.enumerate().map(|(i, t)| paper(i, t, &[])).collect::<Vec<_>>(), "Test").unwrap();
        let v = |name: &str, term: &str| Value { name: name.into(), terms: vec![term.into()], ..Default::default() };
        let a = save_axis(&mut conn, None, "Method", "terms", &[v("Survey", "survey"), v("Experiment", "experiment")]).unwrap();
        let b = save_axis(&mut conn, None, "People", "terms", &[v("Students", "students"), v("Patients", "patients")]).unwrap();
        let cell = compute(&conn, a, b, None).unwrap().cells.remove(0).remove(1);
        assert_eq!((cell.observed, cell.expected), (shared, 3.0));
        cell.state
    };
    assert_eq!((state(0), state(1), state(2)), (State::Candidate, State::Unsure, State::Filled));
}
