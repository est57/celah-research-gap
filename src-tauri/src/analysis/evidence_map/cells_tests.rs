//! What the researcher does with a cell, and the search built from it.

use super::search::CellSearch;
use super::tests::setup;
use super::*;
use crate::db::facets::{clear_cell, mark_irrelevant, save_axis, save_gap, set_entry, Value};

fn ids(conn: &Connection) -> Vec<Vec<i64>> {
    facets::axes(conn).unwrap().iter().map(|a| a.values.iter().map(|v| v.id.unwrap()).collect()).collect()
}

#[test]
fn a_ruled_out_cell_is_no_candidate_and_a_saved_one_names_its_gap() {
    let (conn, a, b) = setup(10);
    let v = ids(&conn);
    mark_irrelevant(&conn, v[0][0], v[1][1]).unwrap();
    // The mark holds whichever aspect is the row.
    assert_eq!(compute(&conn, a, b, None).unwrap().cells[0][1].state, State::Irrelevant);
    assert_eq!(compute(&conn, b, a, None).unwrap().cells[1][0].state, State::Irrelevant);
    clear_cell(&conn, v[1][1], v[0][0]).unwrap();
    assert!(clear_cell(&conn, v[1][1], v[0][0]).is_err());
    let key = save_gap(&conn, v[1][1], v[0][0], "tb").unwrap();
    assert_eq!(key, format!("evidence:survey:patients:{}-{}", v[0][0], v[1][1]));
    let m = compute(&conn, a, b, None).unwrap();
    assert_eq!((m.cells[0][1].state, m.cells[0][1].gap.as_ref()), (State::Candidate, Some(&key)));
    assert_eq!(save_gap(&conn, v[0][0], v[1][1], "").unwrap(), key, "saving again changes nothing");
    mark_irrelevant(&conn, v[0][0], v[1][1]).unwrap();
    assert!(saved(&conn).unwrap().is_empty(), "ruling it out removes the gap");
    assert!(save_gap(&conn, v[0][0], v[0][1], "").is_err(), "both categories of one aspect");
    assert!(both_used(&conn, v[0][0], v[1][1]).is_ok() && both_used(&conn, v[0][0], v[1][2]).is_err(), "nobody studies farmers");
}

#[test]
fn a_third_aspect_limits_the_documents() {
    let (mut conn, a, b) = setup(10);
    let v = |name: &str, code: &str| Value { name: name.into(), code: Some(code.into()), ..Default::default() };
    let place = save_axis(&mut conn, None, "Place", "country", &[v("Kenya", "KE"), v("Peru", "PE")]).unwrap();
    let ids = ids(&conn);
    for paper in 1..=8 {
        set_entry(&mut conn, paper, place, &[ids[2][1]]).unwrap();
    }
    let m = compute(&conn, a, b, Some(ids[2][1])).unwrap();
    assert_eq!((m.documents, m.both, m.cells[0][0].observed), (8, 8, 8), "eight surveys of students in Peru");
    let rest = compute(&conn, a, b, Some(ids[2][0])).unwrap();
    assert_eq!((rest.documents, rest.cells[0][0].observed), (42, 12));
    let cell = Pick::Cell { row: ids[0][0], col: ids[1][0] };
    let page = documents(&conn, a, b, Some(ids[2][1]), cell, 0).unwrap();
    assert_eq!((page.total, page.docs[0].places.len()), (8, 2));
    assert!(compute(&conn, a, b, Some(ids[0][0])).is_err(), "a category of the row itself");
    assert!(compute(&conn, a, b, Some(999)).is_err());
    let csv = String::from_utf8(crate::export::evidence::write(&conn, a, b, Some(ids[2][1])).unwrap()).unwrap();
    assert_eq!(csv.lines().count(), 7);
    assert!(csv.contains("Method,Survey,People,Students,Place: Peru,8,8.0,covered,no,8,0,8,100,60,"));
}

#[test]
fn the_search_uses_every_term_and_reads_the_answer_like_the_map() {
    let (mut conn, ..) = setup(0);
    let t = |name: &str, terms: &[&str]| Value { name: name.into(), terms: terms.iter().map(|t| t.to_string()).collect(), ..Default::default() };
    save_axis(&mut conn, None, "Metode", "terms", &[t("Survei", &["survey*", "focus group", "x\" OR (y"]), t("Uji", &["trial"])]).unwrap();
    let c = |name: &str, code: &str| Value { name: name.into(), code: Some(code.into()), ..Default::default() };
    save_axis(&mut conn, None, "Lokasi", "country", &[c("Jepang", "JP"), c("United States", "US")]).unwrap();
    let v = ids(&conn);
    let s = CellSearch::new(&conn, v[2][0], v[3][0], "Tuberculosis, TB").unwrap();
    assert_eq!(s.query(), "(tuberculosis OR tuberculosi OR tb OR tbs) AND (survey* OR \"focus group\" OR \"x or y\") AND (japan OR jepang)");
    assert_eq!(s.plain(), "tuberculosis survey japan");
    assert!(s.matches("Surveys of tuberculosis in Japan", None, &[]));
    assert!(s.matches("TB services", Some("A focus group study."), &["JP".into()]), "the authors' country counts as in the map");
    assert!(!s.matches("TB services in Kenya", Some("A focus group study."), &["JP".into()]), "the text names another country");
    assert!(!s.matches("Surveys of asthma in Japan", None, &[]));
    let any = CellSearch::new(&conn, v[2][1], v[3][1], " ").unwrap();
    assert!(any.topic.is_empty() && any.query().starts_with("(trial) AND (") && !any.query().contains("us "));
    assert!(CellSearch::new(&conn, v[2][0], v[2][1], "").is_err() && CellSearch::new(&conn, v[2][0], v[3][0], "a").is_err());
}
