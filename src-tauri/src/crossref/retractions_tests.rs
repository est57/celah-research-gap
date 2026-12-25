use super::{askable, by_doi, parse};

#[test]
fn keeps_the_most_serious_notice_and_ignores_corrections() {
    let body = br#"{"message":{"items":[
        {"DOI":"10.1/A","updated-by":[
            {"DOI":"10.1/eoc","type":"expression_of_concern","updated":{"date-time":"2020-06-03T00:00:00Z"}},
            {"DOI":"10.1/late","type":"retraction","updated":{"date-time":"2020-06-05T00:00:00Z"}},
            {"DOI":"10.1/first","type":"Retraction","updated":{"date-time":"2020-05-22T00:00:00Z"}}]},
        {"DOI":"10.1/b","updated-by":[{"DOI":"10.1/x","type":"erratum"},{"type":null}]},
        {"DOI":"10.1/c","updated-by":[{"DOI":"javascript:alert(1)","type":"expression-of-concern","updated":{"date-time":"soon"}}]},
        {"DOI":"10.1/d"}]}}"#;
    let found = parse(body).unwrap();
    let a = found[0].1.as_ref().unwrap();
    assert_eq!((found[0].0.as_str(), a.status, a.doi.as_deref(), a.date.as_deref()), ("10.1/a", "retracted", Some("10.1/first"), Some("2020-05-22")));
    assert_eq!(found[1].1, None, "a correction is not a warning");
    let c = found[2].1.as_ref().unwrap();
    assert_eq!((c.status, c.doi.as_deref(), c.date.as_deref()), ("concern", None, None), "only real DOIs and dates are kept");
    assert_eq!(found[3].1, None);
    assert!(parse(b"<html>").is_err());
}

/// Shaped like the withdrawn Lancet article on hydroxychloroquine and its notice.
#[test]
fn a_notice_is_not_retracted_by_its_own_article() {
    let body = br#"{"message":{"items":[
        {"DOI":"10.1/notice","title":["Retraction\u2014Some registry analysis"],
         "updated-by":[{"DOI":"10.1/article","type":"retraction","source":"publisher"},{"DOI":"10.1/other","type":"retraction","source":"publisher"}],
         "update-to":[{"DOI":"10.1/ARTICLE","type":"retraction","source":"retraction-watch"},{"DOI":"10.1/other","type":"erratum"}]},
        {"DOI":"10.1/erratum","updated-by":[{"DOI":"10.1/x","type":"retraction"}],"update-to":[{"DOI":"10.1/x","type":"erratum"}]},
        {"DOI":"10.1/article","title":["Some registry analysis"],
         "updated-by":[{"DOI":"10.1/comment","type":"retraction","source":"publisher","updated":{"date-time":"2020-05-22T00:00:00Z"}},
            {"DOI":"10.1/notice","type":"retraction","source":"retraction-watch","updated":{"date-time":"2020-06-05T00:00:00Z"}}],
         "update-to":[{"DOI":"10.1/notice","type":"retraction","source":"publisher"}]},
        {"DOI":"10.1/marked","title":["RETRACTED: Another study"],
         "updated-by":[{"DOI":"10.1/n2","type":"retraction","source":"publisher"}],
         "update-to":[{"DOI":"10.1/n2","type":"retraction","source":"publisher"}]},
        {"DOI":"10.1/oneway","title":["Retraction rates in science"],"updated-by":[{"DOI":"10.1/n3","type":"retraction","source":"publisher"}]}]}}"#;
    let found = parse(body).unwrap();
    assert_eq!(found[2].1.as_ref().unwrap().doi.as_deref(), Some("10.1/notice"), "the link opens the real notice");
    let flagged: Vec<_> = found.into_iter().filter(|f| f.1.is_some()).map(|f| f.0).collect();
    assert_eq!(flagged, ["10.1/erratum", "10.1/article", "10.1/marked", "10.1/oneway"]);
}

#[test]
fn asks_only_well_formed_dois() {
    for ok in ["10.1038/nature14539", "10.1016.12/x", "10.1002/(sici)1097-0258(19980815/30)17:15/16<1661::aid-sim968>3.0.co;2-2"] {
        assert!(askable(ok), "{ok}");
    }
    for bad in ["10.", "10.1234", "10.1/x", "10.1234/", "10.12ab/x", "10.1234./x", "10.1234/a,b", "doi:10.1234/x"] {
        assert!(!askable(bad), "{bad}");
    }
}

#[tokio::test]
async fn rejects_unsafe_dois_before_any_request() {
    let client = crate::http::client().unwrap();
    assert!(by_doi(&client, &[]).await.is_err());
    assert!(by_doi(&client, &["10.1234/a,doi:10.2345/b".to_string()]).await.is_err(), "no filter injection");
}

/// Hits the real API. Run with: cargo test retractions -- --ignored
#[tokio::test]
#[ignore]
async fn finds_known_retractions() {
    let dois = ["10.1016/s0140-6736(97)11096-0", "10.1016/s0140-6736(20)31180-6", "10.1038/nature14539", "10.1016/s0140-6736(20)31324-6", "10.1016/s0140-6736(20)31528-2"].map(String::from);
    let found = by_doi(&crate::http::client().unwrap(), &dois).await.unwrap();
    println!("{found:?}");
    let status = |d: &str| found.iter().find(|f| f.0 == d).unwrap().1.as_ref().map(|n| n.status);
    assert_eq!(status(&dois[0]), Some("retracted"));
    assert_eq!(status(&dois[1]), Some("retracted"));
    assert_eq!(found.iter().find(|f| f.0 == dois[1]).unwrap().1.as_ref().unwrap().doi.as_deref(), Some(dois[3].as_str()));
    assert_eq!(status(&dois[2]), None);
    assert_eq!((status(&dois[3]), status(&dois[4])), (None, None), "the notices themselves");
}
