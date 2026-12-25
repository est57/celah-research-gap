use super::file::{parse, Body, File};
use super::{first, second, state::state};
use crate::db::insert::insert_many;
use crate::db::{ai_screening, open_memory, papers::NewPaper, screening};
use rusqlite::Connection;

fn collection(n: usize) -> Connection {
    let mut conn = open_memory();
    let items: Vec<_> = (0..n).map(|i| NewPaper { ext_id: format!("openalex:W{i}"), title: format!("Study number {i}"), year: Some(2020), abstract_text: Some("Text".into()), ..Default::default() }).collect();
    insert_many(&mut conn, &items, "OpenAlex").unwrap();
    conn
}

fn read(bytes: Vec<u8>) -> File {
    parse(&String::from_utf8(bytes).unwrap()).unwrap()
}

/// Opens the file in an empty project, whose document ids differ from the sender's.
fn colleague(bytes: Vec<u8>) -> Connection {
    let mut conn = open_memory();
    let f = read(bytes);
    let Body::Task { criteria, mut documents } = f.body else { panic!("a task file") };
    documents.reverse();
    second::open(&mut conn, &f.head.token, &criteria, &documents).unwrap();
    conn
}

fn screen(conn: &mut Connection, title: &str, decision: &str) {
    let id: i64 = conn.query_row("SELECT id FROM papers WHERE title = ?1", [title], |r| r.get(0)).unwrap();
    screening::set(conn, &[id], Some(decision), if decision == "exclude" { "design" } else { "" }, "").unwrap();
}

fn receive(conn: &mut Connection, bytes: Vec<u8>) -> crate::error::AppResult<usize> {
    let f = read(bytes);
    let Body::Result { decisions } = f.body else { panic!("a result file") };
    first::receive(conn, &f.head.token, &decisions)
}

#[test]
fn two_projects_exchange_files_and_settle_differences() {
    let mut a = collection(4);
    ai_screening::set_criteria(&a, "Studies on cough audio").unwrap();
    screen(&mut a, "Study number 0", "include");
    first::start(&mut a, 100).unwrap();
    let (bytes, n) = first::task(&a).unwrap();
    assert_eq!(n, 4);
    assert!(!String::from_utf8_lossy(&bytes).contains("\"include\""), "decisions are not sent");

    let mut b = colleague(bytes);
    assert_eq!(ai_screening::criteria(&b).unwrap(), "Studies on cough audio");
    assert!(second::result(&b).is_err(), "nothing decided yet");
    for (i, d) in ["include", "exclude", "exclude"].iter().enumerate() {
        screen(&mut b, &format!("Study number {i}"), d);
    }
    let (back, sent) = second::result(&b).unwrap();
    assert_eq!((sent, state(&b).unwrap().done), (3, 3));

    assert!(receive(&mut a, back.clone()).is_err(), "the own screening must be finished first");
    for i in 1..4 {
        screen(&mut a, &format!("Study number {i}"), if i == 2 { "exclude" } else { "include" });
    }
    assert_eq!(receive(&mut a, back.clone()).unwrap(), 3);
    let s = state(&a).unwrap();
    assert_eq!((s.received, s.differing, s.settled, s.conflicts.len()), (3, 1, 0, 1));
    assert_eq!(s.agreement.as_ref().unwrap().table, [[1, 1], [0, 1]]);
    let c = &s.conflicts[0];
    assert_eq!((c.title.as_str(), c.first.as_str(), c.second_reason.as_str()), ("Study number 1", "include", "design"));

    // The colleague's reason comes along, and settling does not raise the agreement.
    let id = c.paper_id;
    first::resolve(&mut a, id, "exclude").unwrap();
    let (rows, _) = screening::page(&a, "exclude", Some("number 1"), 5, 0).unwrap();
    assert_eq!(rows[0].reason, "design");
    assert_eq!(receive(&mut a, back).unwrap(), 0, "a second import changes nothing");
    let s = state(&a).unwrap();
    assert_eq!((s.settled, s.conflicts.len(), s.agreement.unwrap().table), (1, 0, [[1, 1], [0, 1]]));

    // The last decision can follow later.
    screen(&mut b, "Study number 3", "include");
    assert_eq!(receive(&mut a, second::result(&b).unwrap().0).unwrap(), 1);
}

#[test]
fn guards_projects_and_sets() {
    let mut a = collection(8);
    assert!(first::task(&a).is_err() && first::start(&mut a, 50).is_err());
    first::start(&mut a, 25).unwrap();
    let (bytes, n) = first::task(&a).unwrap();
    assert_eq!(n, 2);
    let mut b = colleague(bytes.clone());
    assert!(first::start(&mut b, 100).is_err(), "a colleague's project does not send");
    let f = read(bytes);
    let Body::Task { documents, .. } = f.body else { panic!() };
    assert!(second::open(&mut a, &f.head.token, "", &documents).is_err(), "only in an empty project");
    // A new set no longer takes the results of the old one.
    let titles: Vec<String> = documents.iter().map(|d| d.title.clone()).collect();
    for t in &titles { screen(&mut b, t, "include"); }
    first::start(&mut a, 100).unwrap();
    assert!(receive(&mut a, second::result(&b).unwrap().0).is_err());
}

#[test]
fn rejects_and_cleans_foreign_files() {
    let head = r#""format":"celah-screening","version":1,"token":"0123456789abcdef0123456789abcdef""#;
    let doc = |id: &str, r: i64| format!(r#"{{"ref":{r},"extId":"{id}","doi":null,"title":"A","year":99999,"authors":"","source":null,"docType":null,"abstractText":"a\u0007b","keywords":null}}"#);
    let task = |docs: &str| format!(r#"{{{head},"kind":"task","criteria":"","documents":[{docs}]}}"#);
    let Body::Task { documents, .. } = parse(&task(&doc("scopus:../../x", 5))).unwrap().body else { panic!() };
    let p = documents[0].paper();
    assert_eq!((p.ext_id.as_str(), p.year), ("celah-ref:5", None));
    assert!(!p.abstract_text.unwrap().contains('\u{7}'));
    let twice = format!("{},{}", doc("a", 1), doc("b", 1));
    for bad in ["{}", "[]", &task(""), &task(&twice), &task(&doc("a", 0)), &task(&doc("a", 1)).replace("0123", "zzzz"), &task(&doc("a", 1)).replace("\"version\":1", "\"version\":2"),
        &format!(r#"{{{head},"kind":"result","decisions":[{{"ref":1,"decision":"maybe"}}]}}"#)] {
        assert!(parse(bad).is_err(), "{bad}");
    }
    let Body::Result { decisions } = parse(&format!(r#"{{{head},"kind":"result","decisions":[{{"ref":1,"decision":"exclude","reason":"x"}}]}}"#)).unwrap().body else { panic!() };
    assert_eq!(decisions[0].reason, "other");
}
