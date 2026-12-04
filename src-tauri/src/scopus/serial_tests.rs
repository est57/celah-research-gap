use super::{issn, parse, quartile};
use serde_json::json;

#[test]
fn reads_metrics_and_takes_the_best_subject_percentile() {
    let body = json!({"serial-metadata-response": {"entry": [{
        "dc:title": "Neurocomputing", "source-id": "24807", "prism:issn": "0925-2312", "prism:eIssn": "1872-8286",
        "subject-area": [{"@code": "1702", "@abbrev": "COMP", "$": "Artificial Intelligence"}, {"@code": "1706", "$": "Computer Science Applications"}],
        "SJRList": {"SJR": [{"@year": "2022", "$": "1.40"}, {"@year": "2023", "$": "1.48"}]},
        "SNIPList": {"SNIP": {"@year": "2023", "$": "1.39"}},
        "citeScoreYearInfoList": {
            "citeScoreCurrentMetric": "13.1", "citeScoreCurrentMetricYear": "2023",
            "citeScoreYearInfo": [
                {"@year": "2024", "@status": "In-Progress", "citeScoreInformationList": [{"citeScoreInfo": [{"docType": "all", "citeScoreSubjectRank": [{"subjectCode": "1702", "percentile": "99"}]}]}]},
                {"@year": "2023", "@status": "Complete", "citeScoreInformationList": [{"citeScoreInfo": [
                    {"docType": "all", "citeScoreSubjectRank": [{"subjectCode": "1702", "percentile": "82"}, {"subjectCode": "1706", "percentile": "88"}]},
                    {"docType": "ar", "citeScoreSubjectRank": [{"subjectCode": "1702", "percentile": "97"}]}
                ]}]}
            ]}
    }]}});
    let s = parse(&body).unwrap();
    assert_eq!(s.issns, vec!["09252312", "18728286"]);
    assert_eq!((s.citescore, s.citescore_year, s.sjr, s.snip, s.metric_year), (Some(13.1), Some(2023), Some(1.48), Some(1.39), Some(2023)));
    assert_eq!((s.percentile, s.quartile.as_deref()), (Some(88), Some("Q1")), "the current year and the all-types row only");
    assert_eq!(s.subjects.as_deref(), Some("Artificial Intelligence; Computer Science Applications"));
}

#[test]
fn single_objects_errors_and_missing_metrics() {
    let one = json!({"serial-metadata-response": {"entry": {"dc:title": "Local Bulletin", "prism:issn": "1234-567X"}}});
    let s = parse(&one).unwrap();
    assert_eq!((s.issns, s.quartile, s.citescore), (vec!["1234567X".to_string()], None, None));
    let missing = json!({"serial-metadata-response": {"entry": [{"@_fa": "true", "error": "Not Found"}]}});
    assert!(parse(&missing).is_none());
    assert!(parse(&json!({})).is_none());
}

#[test]
fn issns_and_quartile_bands() {
    assert_eq!(issn("0036-1984").as_deref(), Some("00361984"));
    assert_eq!(issn("1234567x").as_deref(), Some("1234567X"));
    assert!(issn("12345").is_none() && issn("ABCD-1234").is_none());
    assert_eq!([99, 75, 74, 50, 49, 25, 24, 0].map(quartile), ["Q1", "Q1", "Q2", "Q2", "Q3", "Q3", "Q4", "Q4"]);
}
