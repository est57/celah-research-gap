use super::ai::{parse, plan, Todo};
use super::tests::setup;
use super::*;
use crate::db::facets::{axes, clear_ai, save_ai, save_axis, set_entry, AiAnswer, Outcome, Value};
use serde_json::json;

fn answer(outcome: Outcome, values: &[i64]) -> AiAnswer {
    AiAnswer { outcome, values: values.iter().map(|v| (*v, "a quote from the text".into())).collect(), quote: String::new() }
}

fn ids(conn: &Connection) -> Vec<Vec<i64>> {
    axes(conn).unwrap().iter().map(|a| a.values.iter().map(|v| v.id.unwrap()).collect()).collect()
}

#[test]
fn keeps_only_answers_with_a_real_quote() {
    let (conn, a, b) = setup(1);
    let v = ids(&conn);
    let list: [Axis; 2] = axes(&conn).unwrap().try_into().unwrap();
    let docs = |id| Todo { paper: id, title: "Health of rural pupils".into(), abstract_text: "We asked 200 pupils to fill in a form about sleep.".into(), axes: vec![a, b] };
    let item = |id: i64, aspect: i64, findings: serde_json::Value| json!({ "id": id, "aspect": aspect, "findings": findings });
    let real = "pupils to fill in a form";
    let reply = json!({ "items": [
        item(1, a, json!([{ "category": v[0][0], "quote": real }, { "category": v[0][0], "quote": real }, { "category": v[0][1], "quote": "patients were randomly assigned" }])),
        item(1, b, json!([{ "category": 0, "quote": real }])),
        item(1, a, json!([])),
        item(2, a, json!([])),
        item(2, b, json!([{ "category": v[0][0], "quote": real }])),
        item(3, a, json!([{ "category": v[0][0], "quote": "invented words about a survey" }])),
        item(9, a, json!([])),
    ]});
    let got = parse(&reply, &[docs(1), docs(2), docs(3)], &list);
    let shape: Vec<_> = got.iter().map(|(p, x, r)| (*p, *x == a, r.outcome, r.values.len())).collect();
    assert_eq!(shape, [
        (1, true, Outcome::Listed, 1), (1, false, Outcome::Other, 0), (2, true, Outcome::None, 0),
        (2, false, Outcome::Rejected, 0), (3, true, Outcome::Rejected, 0),
    ], "a category of the other aspect and an invented quote are refused; document 9 was never asked");
    assert!(parse(&json!({ "items": "no" }), &[docs(1)], &list).is_empty());
}

#[test]
fn answers_count_after_the_researcher_and_rejected_ones_stay_unread() {
    let (mut conn, a, b) = setup(5);
    let v = ids(&conn);
    let open = plan(&conn, a, b, None).unwrap().docs;
    assert_eq!((open.len(), open[0].axes.len()), (5, 2));
    let p: Vec<i64> = open.iter().map(|d| d.paper).collect();
    for (paper, x) in [(p[0], answer(Outcome::Listed, &[v[0][0]])), (p[1], answer(Outcome::None, &[])), (p[2], answer(Outcome::Other, &[])), (p[3], answer(Outcome::Rejected, &[]))] {
        save_ai(&conn, paper, a, &x, "m").unwrap();
    }
    save_ai(&conn, p[0], b, &answer(Outcome::Listed, &[v[1][1]]), "m").unwrap();
    let m = compute(&conn, a, b, None).unwrap();
    assert_eq!((m.both, m.by_ai, m.on_rows, m.cells[0][1].observed), (41, 1, 43, 1));
    // Four wait for the column; only the last is still open on the rows.
    let left = plan(&conn, a, b, None).unwrap().docs;
    assert_eq!(left.iter().map(|d| (d.paper, d.axes.len())).collect::<Vec<_>>(), [(p[1], 1), (p[2], 1), (p[3], 1), (p[4], 2)]);
    let cell = documents(&conn, a, b, None, Pick::Cell { row: v[0][0], col: v[1][1] }, 0).unwrap();
    assert_eq!((cell.docs[0].places[0].origin, cell.docs[0].places[0].quotes.len()), ("ai", 1));
    // Everything AI answered can be listed, also what is in no cell; the rejected one cannot.
    assert_eq!(documents(&conn, a, b, None, Pick::Ai, 0).unwrap().total, 3);
    assert_eq!(axes(&conn).unwrap().iter().map(|x| x.ai).collect::<Vec<_>>(), [4, 1]);
    // The researcher's entry goes first, and clearing the AI leaves it.
    set_entry(&mut conn, p[0], a, &[v[0][1]]).unwrap();
    assert_eq!(compute(&conn, a, b, None).unwrap().cells[1][1].observed, 21);
    assert_eq!(clear_ai(&mut conn, &[a, b]).unwrap(), 5);
    let m = compute(&conn, a, b, None).unwrap();
    assert_eq!((m.both, m.by_ai, m.on_rows), (40, 0, 41));
}

#[test]
fn a_changed_list_of_categories_reopens_what_did_not_fit() {
    let (mut conn, a, b) = setup(3);
    let v = ids(&conn);
    let p: Vec<i64> = plan(&conn, a, b, None).unwrap().docs.iter().map(|d| d.paper).collect();
    save_ai(&conn, p[0], a, &answer(Outcome::Listed, &[v[0][0]]), "m").unwrap();
    save_ai(&conn, p[1], a, &answer(Outcome::None, &[]), "m").unwrap();
    let mut values = axes(&conn).unwrap()[0].values.clone();
    let rows = |conn: &Connection| compute(conn, a, b, None).unwrap().on_rows;
    save_axis(&mut conn, Some(a), "Method", "terms", &values).unwrap();
    assert_eq!(rows(&conn), 42, "saving the same categories changes nothing");
    values.push(Value { name: "Review".into(), terms: vec!["review".into()], ..Default::default() });
    save_axis(&mut conn, Some(a), "Method", "terms", &values).unwrap();
    assert_eq!(rows(&conn), 41);
    // Its only category goes, so the document is unread, not "not stated".
    let values = axes(&conn).unwrap()[0].values[1..].to_vec();
    save_axis(&mut conn, Some(a), "Method", "terms", &values).unwrap();
    assert!(plan(&conn, a, b, None).unwrap().docs.iter().any(|d| d.paper == p[0] && d.axes.contains(&a)));
}

#[test]
fn a_merged_duplicate_hands_over_its_ai_answers() {
    let (mut conn, a, b) = setup(2);
    let v = ids(&conn);
    let p: Vec<i64> = plan(&conn, a, b, None).unwrap().docs.iter().map(|d| d.paper).collect();
    save_ai(&conn, p[1], a, &answer(Outcome::Listed, &[v[0][0]]), "m").unwrap();
    crate::db::duplicates::merge(&mut conn, p[0], p[1]).unwrap();
    let got = crate::db::facets::ai_answers(&conn, a).unwrap();
    assert_eq!((got.len(), got[&p[0]].values.len()), (1, 1));
}
