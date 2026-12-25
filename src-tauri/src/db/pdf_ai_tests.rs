use super::*;
use crate::db::{duplicates, matrix, matrix_ai, open_memory, pdf_quotes};
use crate::fulltext::{ai::Cell, Quote};

const AIM: &str = "This study aims to screen tuberculosis from cough sounds.";
const RESULT: &str = "The model achieved an AUC of 0.91 on the held-out set.";
const NOTE: &str = "Whether it works in children is for others to settle.";

fn reading() -> Reading {
    let cell = |col, text: &str, quote: &str| Cell { col, text: text.into(), page: 1, quote: quote.into() };
    Reading {
        cells: vec![cell("aim", "Skrining TB", AIM), cell("result", "AUC 0,91", RESULT)],
        notes: vec![
            Quote { page: 2, kind: "gap", text: NOTE.into() },
            Quote { page: 2, kind: "gap", text: "Future work should test field data.".into() },
        ],
        dropped: 0,
    }
}

/// Documents 1 and 2; the first has a PDF, a matrix cell by the researcher, and a reading.
fn project() -> Connection {
    let mut conn = open_memory();
    for id in [1, 2] {
        conn.execute("INSERT INTO papers (id, ext_id, title, abstract, origin) VALUES (?1, ?2, 'T', 'Abstract', 'X')", params![id, format!("x:{id}")]).unwrap();
    }
    let rule = Quote { page: 2, kind: "gap", text: "Future work should test field data. More.".into() };
    pdf_quotes::save(&mut conn, 1, "a.pdf", 3, true, &[rule]).unwrap();
    matrix::save(&conn, 1, "result", "my own result").unwrap();
    assert_eq!(save(&conn, 1, &reading(), "m").unwrap(), (1, 1));
    conn
}

fn row(conn: &Connection, id: i64) -> matrix::MatrixRow {
    matrix::page(conn, "", 0, 0).unwrap().rows.into_iter().find(|r| r.paper_id == id).unwrap()
}

#[test]
fn fills_the_matrix_with_page_and_quote() {
    let conn = project();
    let r = row(&conn, 1);
    assert_eq!((r.cells[0].as_str(), r.origin[0], r.cells[3].as_str(), r.origin[3]), ("Skrining TB", "pdf", "my own result", "user"));
    let s = r.sources[0].as_ref().unwrap();
    assert_eq!((s.page, s.quote.as_str()), (1, AIM));
    assert!(r.sources[3].is_none());
    let info = pdf_quotes::info(&conn, 1).unwrap().unwrap();
    assert_eq!(info.quotes.iter().map(|q| q.source.as_str()).collect::<Vec<_>>(), ["rule", "ai"], "a sentence already found is not repeated");
    assert_eq!(info.ai.unwrap().cells.len(), 2);
    assert_eq!(matrix_ai::remaining(&conn).unwrap(), 1, "abstract filling skips it");
    assert_eq!(save(&conn, 1, &reading(), "m").unwrap(), (1, 1), "reading again replaces");
}

#[test]
fn a_new_file_keeps_only_answers_it_supports() {
    let conn = project();
    let same = vec!["cover".to_string(), format!("{AIM} {RESULT}"), NOTE.into()];
    recheck(&conn, 1, &same).unwrap();
    assert_eq!(row(&conn, 1).sources[0].as_ref().unwrap().page, 2);
    recheck(&conn, 1, &[NOTE.to_string()]).unwrap();
    assert_eq!((row(&conn, 1).origin[0], read(&conn, 1).unwrap().unwrap().cells.len()), ("draft", 0));
    recheck(&conn, 1, &["another article".to_string()]).unwrap();
    assert!(read(&conn, 1).unwrap().is_none());
    assert_eq!(row(&conn, 1).cells[3], "my own result");
}

#[test]
fn detaching_removes_what_ai_read_but_not_edits() {
    let mut conn = project();
    matrix::save(&conn, 1, "aim", "my own aim").unwrap();
    pdf_quotes::remove(&mut conn, 1).unwrap();
    assert_eq!((row(&conn, 1).cells[0].as_str(), row(&conn, 1).origin[0]), ("my own aim", "user"));
    let left: i64 = conn.query_row("SELECT (SELECT COUNT(*) FROM pdf_ai_cells) + (SELECT COUNT(*) FROM paper_quotes)", [], |r| r.get(0)).unwrap();
    assert_eq!((left, matrix_ai::remaining(&conn).unwrap()), (0, 2));
}

#[test]
fn a_merged_duplicate_hands_everything_over() {
    let mut conn = project();
    duplicates::merge(&mut conn, 2, 1).unwrap();
    let r = row(&conn, 2);
    assert_eq!((r.origin[0], r.cells[3].as_str(), r.origin[3]), ("pdf", "my own result", "user"));
    assert_eq!(matrix_ai::remaining(&conn).unwrap(), 0);
}

#[test]
fn the_researchers_cells_survive_a_merge_without_a_pdf() {
    let mut conn = project();
    conn.execute("INSERT INTO paper_matrix (paper_id, col, text, source) VALUES (1, 'method', 'by ai', 'ai')", []).unwrap();
    matrix::save(&conn, 2, "method", "mine").unwrap();
    duplicates::merge(&mut conn, 1, 2).unwrap();
    assert_eq!((row(&conn, 1).cells[1].as_str(), row(&conn, 1).cells[3].as_str()), ("mine", "my own result"));
}
