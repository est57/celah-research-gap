use super::{all_tags, clean_tags, detail, save, TagCount};
use crate::db::insert::insert_many;
use crate::db::{open_memory, papers::{list, NewPaper}};

fn tags(list: &[&str]) -> Vec<String> {
    list.iter().map(|t| t.to_string()).collect()
}

#[test]
fn notes_and_tags_are_saved_listed_and_filtered() {
    let mut conn = open_memory();
    let paper = |id: &str| NewPaper { ext_id: id.into(), title: format!("Paper {id}"), year: Some(2024), ..Default::default() };
    insert_many(&mut conn, &[paper("a"), paper("b")], "Scopus").unwrap();
    let ids: Vec<i64> = conn.prepare("SELECT id FROM papers ORDER BY id").unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();

    let t = clean_tags(&tags(&[" bab 2 ", "Sudah dibaca", "sudah   dibaca", ""])).unwrap();
    assert_eq!(t, tags(&["bab 2", "Sudah dibaca"]), "trimmed, spaces folded, case-insensitive repeats dropped");
    assert!(save(&mut conn, ids[0], "Kutip untuk metode.", &t).unwrap());
    assert!(save(&mut conn, ids[1], "", &tags(&["bab 2"])).unwrap());
    assert!(!save(&mut conn, 9_999, "x", &[]).unwrap());

    let d = detail(&conn, ids[0]).unwrap().unwrap();
    assert_eq!((d.note.as_str(), d.tags.clone()), ("Kutip untuk metode.", tags(&["bab 2", "Sudah dibaca"])));
    assert_eq!(all_tags(&conn).unwrap()[0], TagCount { tag: "bab 2".into(), n: 2 });

    let (rows, total) = list(&conn, None, Some("Sudah dibaca"), 50, 0).unwrap();
    assert_eq!((total, rows[0].has_note, rows[0].tags.as_deref()), (1, true, Some("bab 2; Sudah dibaca")));
    let (rows, _) = list(&conn, None, Some("bab 2"), 50, 0).unwrap();
    assert!(rows.iter().any(|r| !r.has_note), "an empty note is not counted");

    // Clearing removes both; deleting the document removes its tags.
    save(&mut conn, ids[0], "", &[]).unwrap();
    assert_eq!(detail(&conn, ids[0]).unwrap().unwrap().tags.len(), 0);
    conn.execute("DELETE FROM papers WHERE id = ?1", [ids[1]]).unwrap();
    assert!(all_tags(&conn).unwrap().is_empty());
}

#[test]
fn rejects_bad_tags() {
    assert!(clean_tags(&tags(&["a;b"])).is_err());
    assert!(clean_tags(&tags(&[&"x".repeat(41)])).is_err());
    let many: Vec<String> = (0..13).map(|i| format!("t{i}")).collect();
    assert!(clean_tags(&many).is_err());
}
