use super::*;
use std::collections::HashMap;
use crate::db::{duplicates::merge, insert::insert_many, open_memory, papers::NewPaper};

fn value(id: Option<i64>, name: &str) -> Value {
    Value { id, name: name.into(), code: None, terms: vec![name.into()] }
}

fn setup() -> (Connection, i64, Vec<i64>) {
    let mut conn = open_memory();
    let papers: Vec<_> = (0..2).map(|i| NewPaper { ext_id: format!("p{i}"), title: format!("Paper {i}"), ..Default::default() }).collect();
    insert_many(&mut conn, &papers, "Test").unwrap();
    let axis = save_axis(&mut conn, None, "Metode", "terms", &[value(None, "Survei"), value(None, "Eksperimen")]).unwrap();
    let ids = axes(&conn).unwrap()[0].values.iter().map(|v| v.id.unwrap()).collect();
    (conn, axis, ids)
}

#[test]
fn entries_survive_a_rename_and_return_to_the_draft_when_their_category_goes() {
    let (mut conn, axis, ids) = setup();
    set_entry(&mut conn, 1, axis, &[ids[0]]).unwrap();
    set_entry(&mut conn, 2, axis, &[]).unwrap();
    save_axis(&mut conn, Some(axis), "Desain", "terms", &[value(Some(ids[0]), "Angket"), value(Some(ids[1]), "Eksperimen"), value(None, "Kualitatif")]).unwrap();
    let list = axes(&conn).unwrap();
    assert_eq!((list[0].name.as_str(), list[0].values[0].name.as_str(), list[0].entries), ("Desain", "Angket", 2));
    let e = entries(&conn, axis).unwrap();
    assert_eq!((&e[&1], &e[&2]), (&vec![ids[0]], &vec![]), "an empty entry means not stated");
    save_axis(&mut conn, Some(axis), "Desain", "terms", &[value(Some(ids[1]), "Eksperimen"), value(None, "Kualitatif")]).unwrap();
    let e = entries(&conn, axis).unwrap();
    assert!(!e.contains_key(&1) && e.contains_key(&2));
    clear_entry(&mut conn, 2, axis).unwrap();
    assert!(entries(&conn, axis).unwrap().is_empty());
    delete_axis(&conn, axis).unwrap();
    assert!(axes(&conn).unwrap().is_empty() && delete_axis(&conn, axis).is_err());
}

#[test]
fn refuses_what_does_not_fit() {
    let (mut conn, axis, ids) = setup();
    let two = [value(None, "a1"), value(None, "b1")];
    assert!(save_axis(&mut conn, None, "metode", "terms", &two).is_err(), "same name");
    assert!(save_axis(&mut conn, None, "X", "sql", &two).is_err());
    assert!(save_axis(&mut conn, None, "X", "terms", &two[..1]).is_err(), "one category");
    assert!(save_axis(&mut conn, None, "X", "terms", &[value(Some(ids[0]), "a1"), value(None, "b1")]).is_err(), "category of another axis");
    assert!(save_axis(&mut conn, None, &"x".repeat(61), "terms", &two).is_err());
    assert!(save_axis(&mut conn, None, "X", "terms", &[value(None, "*"), value(None, "b1")]).is_err(), "matches everything");
    assert!(save_axis(&mut conn, None, "X", "country", &[value(None, "Atlantis"), value(None, "Kenya")]).is_err());
    save_axis(&mut conn, None, "Lokasi", "country", &[value(None, "Jepang"), value(None, "Kenya")]).unwrap();
    assert_eq!(axes(&conn).unwrap()[1].values[0].code.as_deref(), Some("JP"));
    assert!(set_entry(&mut conn, 1, axis, &[999]).is_err() && set_entry(&mut conn, 999, axis, &[]).is_err());
}

#[test]
fn a_merged_duplicate_hands_over_its_entries() {
    let (mut conn, axis, ids) = setup();
    set_entry(&mut conn, 2, axis, &[ids[1]]).unwrap();
    merge(&mut conn, 1, 2).unwrap();
    assert_eq!(entries(&conn, axis).unwrap(), HashMap::from([(1, vec![ids[1]])]));
}
