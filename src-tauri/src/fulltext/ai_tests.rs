use super::*;

fn doc() -> Vec<String> {
    vec![
        "Cough screening\n\nThis study aims to screen tuberculosis from cough sounds.".into(),
        "Discussion\n\nThe model achieved an AUC of 0.91 on the held-out set. Whether it works in children is an open matter for others to settle.".into(),
        "Appendix table\n\nReferences\n\n1. Doe J. The references are not sent to anyone. 2020.".into(),
        "2. Roe R. More references here.".into(),
    ]
}

#[test]
fn sends_pages_up_to_the_references() {
    let s = sent(&doc());
    assert_eq!((s.len(), s[2].as_str()), (3, "Appendix table"));
    let long = vec!["a ".repeat(60_000), "b ".repeat(60_000), "c".into()];
    assert_eq!(sent(&long).len(), 1, "whole pages within the limit");
    assert_eq!(sent(&["x".repeat(MAX_SENT + 5)])[0].len(), MAX_SENT);
    let text = article("T", &s);
    assert!(text.starts_with("Title: T\n\n[Page 1]\nCough") && text.contains("[Page 3]") && !text.contains("Doe J."));
}

#[test]
fn keeps_only_answers_with_a_real_quote() {
    let reply = json!({
        "aim": { "text": "Skrining TB dari suara batuk", "quote": "This study aims to screen tuberculosis from cough sounds.", "page": 9 },
        "method": { "text": "Transformer", "quote": "We trained an audio spectrogram transformer on phones.", "page": 2 },
        "data": { "text": "", "quote": "", "page": 0 },
        "result": { "text": "AUC 0,91", "quote": "The model achieved an AUC of 0.91 on the held-out set.", "page": 2 },
        "notes": [
            { "kind": "gap", "quote": "Whether it works in children is an open matter for others to settle.", "page": 1 },
            { "kind": "gap", "quote": "Future work should invent something not in the text.", "page": 1 }
        ]
    });
    let r = parse(&reply, &sent(&doc()));
    assert_eq!(r.cells.iter().map(|c| (c.col, c.page)).collect::<Vec<_>>(), [("aim", 1), ("result", 2)], "the page is corrected");
    assert_eq!((r.notes.len(), r.notes[0].page, r.dropped), (1, 2, 2));
    assert_eq!(parse(&json!({}), &doc()).cells.len(), 0);
}

#[test]
fn schema_lists_every_property_as_required() {
    let s = schema();
    assert_eq!(s["required"].as_array().unwrap().len(), s["properties"].as_object().unwrap().len());
}
