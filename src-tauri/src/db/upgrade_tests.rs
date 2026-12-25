//! Opening a collection made with Celah 0.1.13 (schema 33) in this version.

use super::schema::MIGRATIONS;
use super::{matrix, open, SCHEMA_VERSION};
use rusqlite::Connection;

const SHIPPED: usize = 33;
const DATA: &str = "
    INSERT INTO papers (id, ext_id, doi, title, title_key, year, abstract, origin) VALUES
        (1, 'openalex:W1', '10.1234/a', 'First', 'first', 2020, 'We aim to test.', 'OpenAlex'),
        (2, 'scopus:2', NULL, 'Second', 'second', NULL, NULL, 'Scopus');
    INSERT INTO paper_matrix (paper_id, col, text, source) VALUES (1, 'aim', 'mine', 'user'), (1, 'method', 'theirs', 'ai');
    INSERT INTO screening (paper_id, decision, reason) VALUES (1, 'include', ''), (2, 'exclude', 'design');
    INSERT INTO review_drafts (title, paragraphs, refs) VALUES ('T', '[\"p\"]', '[]');
    INSERT INTO gap_deep_checks (gap_key, result) VALUES ('k', '{}');
    INSERT INTO topic_conflicts (topic_title, paper_a, paper_b, about, claim_a, claim_b) VALUES ('T', 1, 2, 'x', 'a', 'b');
    INSERT INTO agent_steps (run_id, tool, arguments, outcome) VALUES ('r', 't', '{}', 'ok');";

fn count(conn: &Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |r| r.get(0)).unwrap()
}

#[test]
fn a_collection_of_the_previous_release_keeps_everything() {
    let dir = std::env::temp_dir().join(format!("celah-upgrade-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("old.sqlite");
    {
        let old = Connection::open(&path).unwrap();
        old.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;").unwrap();
        for sql in &MIGRATIONS[..SHIPPED] {
            old.execute_batch(sql).unwrap();
        }
        old.pragma_update(None, "user_version", SHIPPED as i64).unwrap();
        old.execute_batch(DATA).unwrap();
    }
    // Twice: the second start finds nothing left to do.
    drop(open(&path).unwrap());
    let conn = open(&path).unwrap();
    assert_eq!(count(&conn, "PRAGMA user_version"), SCHEMA_VERSION);
    assert_eq!(conn.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0)).unwrap(), "ok");
    assert!(!conn.prepare("PRAGMA foreign_key_check").unwrap().exists([]).unwrap());
    for (table, n) in [("papers", 2), ("paper_matrix", 2), ("screening", 2), ("review_drafts", 1), ("gap_deep_checks", 1), ("topic_conflicts", 1), ("agent_steps", 1)] {
        assert_eq!(count(&conn, &format!("SELECT COUNT(*) FROM {table}")), n, "{table}");
    }
    let page = matrix::page(&conn, "", 0, 10).unwrap();
    let row = page.rows.iter().find(|r| r.paper_id == 1).unwrap();
    assert_eq!((row.cells[0].as_str(), row.origin[0], row.cells[1].as_str(), row.origin[1]), ("mine", "user", "theirs", "ai"));
    assert!(super::ai_usage::usage(&conn).unwrap().models_unrecorded, "old results name no model");
    assert_eq!(super::retractions::pending(&conn, 10).unwrap(), [(1, "10.1234/a".to_string())]);
    drop(conn);
    std::fs::remove_dir_all(dir).unwrap();
}
