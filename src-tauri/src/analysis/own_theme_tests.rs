use super::fit;
use crate::db::insert::insert_many;
use crate::db::own_themes::{list, save, top_terms};
use crate::db::{open_memory, papers::NewPaper};

fn paper(id: &str, year: i32, kw: &str) -> NewPaper {
    NewPaper { ext_id: id.into(), title: format!("Paper {id}"), year: Some(year), keywords: Some(kw.into()), ..Default::default() }
}

#[test]
fn uploaded_terms_are_placed_against_the_collection() {
    let mine = [paper("m1", 2024, "tinyml; keyword spotting"), paper("m2", 2025, "TinyML; microcontroller"), paper("m3", 2025, "edge ai")];
    let terms = top_terms(&mine);
    assert_eq!((terms[0].term.as_str(), terms[0].n), ("tinyml", 2), "case folded, most common first");

    let mut conn = open_memory();
    let mut items = Vec::new();
    for i in 0..10 {
        items.push(paper(&format!("a{i}"), 2020 + i % 6, "deep learning; image classification"));
        items.push(paper(&format!("b{i}"), 2020 + i % 6, "tinyml; microcontroller; deep learning"));
        items.push(paper(&format!("c{i}"), 2020 + i % 6, "federated learning; privacy"));
    }
    insert_many(&mut conn, &items, "Test").unwrap();
    save(&conn, "Riset saya", &terms, mine.len()).unwrap();
    let fits = fit(&conn, list(&conn).unwrap()).unwrap();
    let f = &fits[0];
    assert_eq!((f.name.as_str(), f.documents, f.collection_total), ("Riset saya", 3, 30));
    assert_eq!(f.collection_docs, 10, "the tinyml/microcontroller documents");
    let weakest = &f.links[0];
    assert_eq!(weakest.together, 0, "a main keyword the theme never meets comes first");
    assert!(f.links.iter().all(|l| l.keyword != "tinyml"), "the theme's own terms are not links");
}

#[test]
fn falls_back_to_title_word_pairs_without_keywords() {
    let p = |id: &str, t: &str| NewPaper { ext_id: id.into(), title: t.into(), ..Default::default() };
    let terms = top_terms(&[p("a", "Keyword spotting on microcontrollers"), p("b", "Efficient keyword spotting")]);
    assert_eq!(terms[0].term, "keyword spotting");
}
