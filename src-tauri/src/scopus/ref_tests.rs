use super::parse;
use serde_json::json;

#[test]
fn writes_references_in_the_scopus_export_style() {
    let body = json!({"abstracts-retrieval-response": {"references": {
        "@total-references": "3",
        "reference": [
            {"@id": "1", "title": "Deep residual learning for image recognition", "sourcetitle": "CVPR",
             "prism:coverDate": "2016-06-01", "ce:doi": "10.1109/CVPR.2016.90",
             "volisspag": {"voliss": {"@volume": "2016"}, "pagerange": {"@first": "770", "@last": "778"}},
             "author-list": {"author": [{"ce:indexed-name": "He K."}, {"ce:surname": "Zhang", "ce:initials": "X."}]}},
            {"@id": "2", "title": {"$": "Chest radiography in tuberculosis"}, "sourcetitle": "Lancet",
             "prism:coverDate": "2019-01-01", "volisspag": {"voliss": {"@volume": 393, "@issue": "10"}},
             "author-list": {"author": {"ce:indexed-name": "Qin Z.Z."}}},
            {"@id": "3", "ref-fulltext": "World Health Organization. Global tuberculosis report 2020. Geneva."}
        ]}}});
    let page = parse(&body, 0);
    assert_eq!(page.total, Some(3));
    let texts: Vec<&str> = page.items.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(texts[0], "He K., Zhang X., Deep residual learning for image recognition, (2016) CVPR, 2016, pp. 770-778, DOI 10.1109/CVPR.2016.90");
    assert_eq!(texts[1], "Qin Z.Z., Chest radiography in tuberculosis, (2019) Lancet, 393 (10)", "a single author arrives as an object");
    assert_eq!(texts[2], "World Health Organization. Global tuberculosis report 2020. Geneva.");
    assert_eq!(page.items.iter().map(|(p, _)| *p).collect::<Vec<_>>(), vec![1, 2, 3]);
}

#[test]
fn texts_give_the_same_cocitation_key_as_scopus_csv_references() {
    let body = json!({"abstracts-retrieval-response": {"references": {"reference": {
        "@id": "7", "title": "Deep learning for chest radiograph diagnosis", "sourcetitle": "PLoS Medicine",
        "prism:coverDate": "2018-11-20", "author-list": {"author": [{"ce:indexed-name": "Rajpurkar P."}]}}}}});
    let page = parse(&body, 0);
    assert_eq!(page.items.len(), 1, "a single reference arrives as an object");
    let api = crate::analysis::refkey::ref_key(&page.items[0].1).unwrap();
    let csv = crate::analysis::refkey::ref_key("Rajpurkar P., Deep learning for chest radiograph diagnosis, (2018) PLoS Medicine, 15 (11)").unwrap();
    assert_eq!(api.0, csv.0);
}

#[test]
fn empty_or_unexpected_bodies_give_nothing() {
    assert!(parse(&json!({}), 0).items.is_empty());
    let odd = json!({"abstracts-retrieval-response": {"references": {"reference": [{"@id": "x"}, 5, "text"]}}});
    assert!(parse(&odd, 0).items.is_empty(), "references without author, title or text are skipped");
    let no_ids = json!({"abstracts-retrieval-response": {"references": {"reference": [{"title": "Alpha study"}, {"title": "Beta study"}]}}});
    assert_eq!(parse(&no_ids, 40).items.iter().map(|(p, _)| *p).collect::<Vec<_>>(), vec![41, 42]);
    let textless = json!({"abstracts-retrieval-response": {"references": {"reference": [{"@id": "41"}, {"@id": "42"}]}}});
    let page = parse(&textless, 40);
    assert!(page.items.is_empty() && page.last == Some(42), "a page without texts still moves paging on");
}
