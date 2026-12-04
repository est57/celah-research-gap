use crate::db::{insert::insert_many, open_memory, papers::NewPaper, sjr};
use crate::import::sjr::Journal;
use crate::scopus::serial_parse::Serial;

fn paper(id: &str, issn: Option<&str>, source: &str) -> NewPaper {
    NewPaper { ext_id: id.into(), title: id.into(), issn: issn.map(Into::into), source_name: Some(source.into()), ..Default::default() }
}

#[test]
fn offers_each_journal_once_and_fills_quartiles_the_sjr_list_misses() {
    let mut conn = open_memory();
    let docs = [
        paper("a", Some("09252312; 18728286"), "Neurocomputing"),
        paper("b", Some("18728286"), "Neurocomputing"),
        paper("c", Some("21693536"), "IEEE Access"),
        paper("d", Some("1234567X"), "Local Bulletin"),
        paper("e", None, "No ISSN"),
    ];
    insert_many(&mut conn, &docs, "Test").unwrap();
    let todo = super::pending(&conn, 10).unwrap();
    assert_eq!(todo.len(), 3, "one lookup per journal, and none without an ISSN: {todo:?}");

    let neuro = Serial { title: Some("Neurocomputing".into()), issns: vec!["09252312".into(), "18728286".into()], citescore: Some(13.1), snip: Some(1.4), sjr: Some(1.5), quartile: Some("Q1".into()), ..Default::default() };
    let access = Serial { title: Some("IEEE Access".into()), issns: vec!["21693536".into()], sjr: Some(0.9), quartile: Some("Q2".into()), ..Default::default() };
    assert!(super::store(&mut conn, &["09252312".into(), "18728286".into()], Some(&neuro)).unwrap());
    assert!(super::store(&mut conn, &["21693536".into()], Some(&access)).unwrap());
    assert!(!super::store(&mut conn, &["1234567X".into()], None).unwrap());
    assert_eq!((super::remaining(&conn).unwrap(), super::found(&conn).unwrap()), (0, 2));

    // The SJR list says Q3 for IEEE Access; it wins over the CiteScore quartile.
    let j = Journal { issns: "21693536".into(), title: "IEEE Access".into(), sjr: Some(0.96), quartile: Some("Q3".into()), categories: None };
    sjr::replace(&mut conn, &[j], Some(2024)).unwrap();
    let sql = format!("SELECT ext_id, {}, {}, {} FROM papers ORDER BY ext_id", *sjr::QUARTILE_SQL, *sjr::SJR_SQL, super::metric_sql("citescore"));
    let mut stmt = conn.prepare(&sql).unwrap();
    let got: Vec<(String, String, Option<f64>, Option<f64>)> = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).unwrap().map(Result::unwrap).collect();
    assert_eq!(got[0], ("a".into(), "Q1".into(), Some(1.5), Some(13.1)));
    assert_eq!(got[1].1, "Q1", "matched through its second ISSN");
    assert_eq!((got[2].1.as_str(), got[2].2), ("Q3", Some(0.96)), "the SJR list wins");
    assert_eq!((got[3].1.as_str(), got[3].2), ("", None));
}
