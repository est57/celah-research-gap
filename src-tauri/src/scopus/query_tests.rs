use super::{build_query, tidy};
use crate::search::SearchQuery;

#[test]
fn the_query_keeps_user_text_inside_its_field() {
    let q = SearchQuery { text: "cough) OR ALL(x".into(), year_from: 2020, year_to: 2025, doc_type: Some("review"), max_results: 25 };
    assert_eq!(build_query(&q), "TITLE-ABS-KEY(cough OR ALLx) AND PUBYEAR > 2019 AND PUBYEAR < 2026 AND DOCTYPE(re)");
}

#[test]
fn plain_keywords_pass_unchanged() {
    assert_eq!(tidy("tuberculosis deep learning screening"), "tuberculosis deep learning screening");
    assert_eq!(tidy("TinyML"), "TinyML");
    assert_eq!(tidy("covid-19 vaccine*"), "covid-19 vaccine*");
}

#[test]
fn a_typed_question_keeps_only_its_content_words() {
    assert_eq!(tidy("How can deep learning detect tuberculosis?"), "deep learning detect tuberculosis");
    assert_eq!(tidy("bagaimana deep learning untuk deteksi tuberkulosis?"), "deep learning deteksi tuberkulosis");
    assert_eq!(tidy("CAN bus intrusion detection"), "CAN bus intrusion detection", "an acronym in capitals stays");
    assert_eq!(tidy("the of"), "the of", "nothing is left out when only function words were typed");
}

#[test]
fn boolean_text_keeps_its_grouping() {
    assert_eq!(tidy("(cnn AND tinyml) OR (lstm AND edge)"), "(cnn AND tinyml) OR (lstm AND edge)");
    assert_eq!(tidy("\"deep learning\" AND tuberculosis"), "\"deep learning\" AND tuberculosis");
    assert_eq!(tidy("{heart attack} OR stroke"), "{heart attack} OR stroke");
    assert_eq!(tidy("behavio?r AND children"), "behavio?r AND children", "a wildcard in boolean text stays");
}

#[test]
fn malformed_text_is_repaired() {
    assert_eq!(tidy("\"deep learning AND tuberculosis"), "deep learning AND tuberculosis", "unpaired quote");
    assert_eq!(tidy("(cnn OR lstm AND tinyml"), "cnn OR lstm AND tinyml", "unpaired bracket");
    assert_eq!(tidy("AND tinyml AND NOT"), "tinyml", "operators at either end");
    assert_eq!(tidy("tinyml and"), "tinyml");
    assert_eq!(tidy("tinyml AND () cnn"), "tinyml AND cnn");
    assert_eq!(tidy("{cnn {lstm}}"), "cnn lstm", "nested braces");
}
