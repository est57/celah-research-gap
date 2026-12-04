use super::to_paper;
use crate::scopus::model::Page;

const COMPLETE: &str = r#"{"search-results":{"opensearch:totalResults":"2","entry":[
 {"eid":"2-s2.0-85100000001","dc:title":"Deep learning for TB screening","dc:creator":"Rahman M.",
  "dc:description":"We screen chest radiographs.","prism:publicationName":"Scientific Reports",
  "prism:issn":"20452322","prism:coverDate":"2023-05-01","prism:doi":"10.1038/S41598-023-0001",
  "citedby-count":"12","subtypeDescription":"Review","authkeywords":"deep learning | tuberculosis",
  "affiliation":[{"affilname":"University of Dhaka","affiliation-city":"Dhaka","affiliation-country":"Bangladesh","afid":"60000001"},
                 {"affilname":"Stanford University","affiliation-city":"Stanford","affiliation-country":"United States"}],
  "author":[{"authname":"Rahman M.","surname":"Rahman","given-name":"Mohammad","authid":"57200000001","afid":[{"@_fa":"true","$":"60000001"}]},{"authname":"Chen L.","surname":"Chen","given-name":"Li"}]},
 {"eid":"bad id","dc:title":"Rejected"}]}}"#;

#[test]
fn maps_complete_entries_onto_papers() {
    let page: Page = serde_json::from_str(COMPLETE).unwrap();
    let papers: Vec<_> = page.results.entry.into_iter().filter_map(to_paper).collect();
    assert_eq!(papers.len(), 1, "an entry with a malformed EID is skipped");
    let p = &papers[0];
    assert_eq!(p.ext_id, "scopus:2-s2.0-85100000001", "same id as Scopus file imports");
    assert_eq!((p.year, p.cited_by, p.doc_type.as_deref()), (Some(2023), 12, Some("review")));
    assert_eq!(p.doi.as_deref(), Some("10.1038/s41598-023-0001"));
    assert_eq!(p.authors, "Rahman, Mohammad; Chen, Li");
    assert_eq!(p.keywords.as_deref(), Some("deep learning; tuberculosis"));
    assert_eq!(p.countries, vec!["BD", "US"]);
    assert_eq!(p.issn.as_deref(), Some("20452322"));
    assert!(p.abstract_text.is_some());
    assert_eq!(p.author_ids[0].scopus.as_deref(), Some("57200000001"));
    assert_eq!(p.affiliations.iter().map(|a| a.scopus_afid.as_deref()).collect::<Vec<_>>(), vec![Some("60000001"), None]);
    assert_eq!(p.author_ids[0].afid.as_deref(), Some("60000001"));
    assert_eq!(p.author_ids[1], Default::default(), "an author without ids keeps its place");
}

#[test]
fn standard_entries_keep_the_first_author_and_empty_sets_give_nothing() {
    let standard = r#"{"search-results":{"opensearch:totalResults":"1","entry":[
      {"eid":"2-s2.0-1","dc:title":"Cough audio","dc:creator":"Chen L.","prism:coverDate":"2021-01-01"}]}}"#;
    let page: Page = serde_json::from_str(standard).unwrap();
    let p = to_paper(page.results.entry.into_iter().next().unwrap()).unwrap();
    assert_eq!((p.authors.as_str(), p.author_count, p.abstract_text.is_none()), ("Chen L.", 1, true));
    let empty = r#"{"search-results":{"opensearch:totalResults":"0","entry":[{"@_fa":"true","error":"Result set was empty"}]}}"#;
    let page: Page = serde_json::from_str(empty).unwrap();
    assert!(page.results.entry.into_iter().filter_map(to_paper).next().is_none());
}

#[test]
fn the_query_keeps_user_text_inside_its_field() {
    let q = crate::search::SearchQuery { text: "cough) OR ALL(x".into(), year_from: 2020, year_to: 2025, doc_type: Some("review"), max_results: 25 };
    assert_eq!(super::super::build_query(&q), "TITLE-ABS-KEY(cough OR ALLx) AND PUBYEAR > 2019 AND PUBYEAR < 2026 AND DOCTYPE(re)");
}

#[test]
fn standard_pages_are_eight_times_larger_than_complete_pages() {
    assert_eq!((super::super::per_page("COMPLETE"), super::super::per_page("STANDARD")), (25, 200));
}
