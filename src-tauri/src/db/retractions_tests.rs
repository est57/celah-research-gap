use super::*;
use crate::db::open_memory;

fn add(conn: &Connection, id: i64, doi: Option<&str>) {
    conn.execute("INSERT INTO papers (id, ext_id, title, doi, origin) VALUES (?1, ?2, ?3, ?4, 'X')", params![id, format!("x:{id}"), format!("T{id}"), doi]).unwrap();
}

#[test]
fn stores_warnings_and_asks_again_only_when_due() {
    let mut conn = open_memory();
    add(&conn, 1, Some("10.1/a"));
    add(&conn, 2, Some("10.1/b"));
    add(&conn, 3, None);
    add(&conn, 4, Some("10.1/c,d"));
    add(&conn, 5, Some("10.5281/data"));
    let asked = pending(&conn, 10).unwrap();
    assert_eq!(asked.iter().map(|a| a.0).collect::<Vec<_>>(), [1, 2, 5], "no DOI or an unsafe DOI is never asked");
    let notice_a = Notice { status: "retracted", doi: Some("10.1/n".into()), date: Some("2020-06-05".into()) };
    let found = HashMap::from([("10.1/a".to_string(), Some(notice_a)), ("10.1/b".to_string(), None)]);
    save(&mut conn, &asked, &found).unwrap();

    let s = status(&conn).unwrap();
    assert_eq!((s.total, s.checked, s.pending, s.retracted, s.concern), (5, 2, 0, 1, 0), "a DOI unknown to Crossref is not counted as checked");
    assert_eq!((s.flagged.len(), s.flagged[0].id, s.flagged[0].has_notice), (1, 1, true));
    assert_eq!(notice(&conn, 1).unwrap().as_deref(), Some("10.1/n"));
    assert_eq!(notice(&conn, 2).unwrap(), None);
    assert_eq!(retracted_titles(&conn, &[2, 1, 99]).unwrap(), ["T1"]);

    expire(&conn).unwrap();
    assert_eq!(remaining(&conn).unwrap(), 3);
    assert_eq!(status(&conn).unwrap().last_checked, s.last_checked, "asking again does not change the date");
    assert_eq!(status(&conn).unwrap().retracted, 1, "a known warning stays while waiting for the new check");
    save(&mut conn, &asked, &HashMap::from([("10.1/a".to_string(), None)])).unwrap();
    assert_eq!(status(&conn).unwrap().retracted, 0);
    assert_eq!(remaining(&conn).unwrap(), 0);
    conn.execute("UPDATE paper_retractions SET checked_at = datetime('now', '-31 days') WHERE paper_id = 2", []).unwrap();
    assert_eq!(remaining(&conn).unwrap(), 1, "an old answer is asked again");
    conn.execute("DELETE FROM papers WHERE id = 1", []).unwrap();
    save(&mut conn, &asked, &found).unwrap();
    assert_eq!(status(&conn).unwrap().flagged, []);
}
