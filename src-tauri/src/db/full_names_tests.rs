use super::{is_initials, upgrade, upgraded};
use crate::db::insert::insert_many;
use crate::db::{open_memory, papers::NewPaper};

#[test]
fn tells_initials_from_full_names() {
    for n in ["Liu, X.", "Do, D.-T.", "Gmitter, F.G.", "Imoize, A.L.", "Liu X"] {
        assert!(is_initials(n), "{n}");
    }
    for n in ["Liu, Xiaoming", "Kliebenstein, Daniel J.", "Rahman, Mohammad"] {
        assert!(!is_initials(n), "{n}");
    }
}

#[test]
fn matches_by_surname_and_turns_openalex_names_around() {
    assert_eq!(upgraded("Liu, X.", "Xiaoming Liu").as_deref(), Some("Liu, Xiaoming"));
    assert_eq!(upgraded("Liu, X.", "Liu, Xiaoming").as_deref(), Some("Liu, Xiaoming"));
    assert_eq!(upgraded("van der Berg, J.", "Jan van der Berg").as_deref(), Some("van der Berg, Jan"));
    assert_eq!(upgraded("Liu, X.", "Yan Wang"), None, "different person");
    assert_eq!(upgraded("Liu, X.", "X. Liu"), None, "no gain");
}

#[test]
fn upgrades_stored_authors_and_the_display_line() {
    let mut conn = open_memory();
    let p = NewPaper { ext_id: "a".into(), title: "T".into(), author_names: vec!["Liu, X.".into(), "Wang, Yan".into()], ..Default::default() };
    insert_many(&mut conn, &[p], "Scopus").unwrap();
    let id: i64 = conn.query_row("SELECT id FROM papers", [], |r| r.get(0)).unwrap();
    assert_eq!(upgrade(&conn, id, &["Xiaoming Liu".into(), "Yan Wang".into()]).unwrap(), 1, "full names stay as they are");
    let (authors, key): (String, String) = conn
        .query_row("SELECT p.authors, a.name_key FROM papers p JOIN paper_authors a ON a.paper_id = p.id WHERE a.position = 0", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap();
    assert_eq!((authors.as_str(), key.as_str()), ("Liu, Xiaoming; Wang, Yan", "liu xiaoming"));
    assert_eq!(upgrade(&conn, id, &["Someone Else".into()]).unwrap(), 0, "a different author count changes nothing");
}

#[test]
fn pending_lists_documents_with_initials_until_checked() {
    let mut conn = open_memory();
    let paper = |id: &str, doi: &str, name: &str| NewPaper { ext_id: id.into(), title: format!("T {id}"), doi: Some(doi.into()), author_names: vec![name.into()], ..Default::default() };
    insert_many(&mut conn, &[paper("a", "10.1/a", "Liu, X."), paper("b", "10.1/b", "Wang, Yan")], "Scopus").unwrap();
    let (todo, n) = super::pending(&conn, 10).unwrap();
    assert_eq!((todo.len(), n, todo[0].1.as_str()), (1, 1, "10.1/a"));
    super::mark_checked(&conn, todo[0].0).unwrap();
    assert_eq!(super::pending(&conn, 0).unwrap().1, 0);
}
