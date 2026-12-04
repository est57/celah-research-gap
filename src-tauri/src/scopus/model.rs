//! Scopus Search API response (application/json). Only the fields Celah uses; the
//! COMPLETE view adds abstracts, author keywords and the full author list.

use serde::Deserialize;

#[derive(Deserialize)]
pub struct Page {
    #[serde(rename = "search-results")]
    pub results: Results,
}

#[derive(Deserialize)]
pub struct Results {
    #[serde(rename = "opensearch:totalResults")]
    pub total: Option<String>,
    #[serde(default)]
    pub entry: Vec<Entry>,
}

#[derive(Deserialize, Default)]
pub struct Entry {
    pub eid: Option<String>,
    #[serde(rename = "dc:title")]
    pub title: Option<String>,
    #[serde(rename = "dc:creator")]
    pub creator: Option<String>,
    #[serde(rename = "dc:description")]
    pub description: Option<String>,
    #[serde(rename = "prism:publicationName")]
    pub publication: Option<String>,
    #[serde(rename = "prism:issn")]
    pub issn: Option<String>,
    #[serde(rename = "prism:eIssn")]
    pub eissn: Option<String>,
    #[serde(rename = "prism:coverDate")]
    pub cover_date: Option<String>,
    #[serde(rename = "prism:doi")]
    pub doi: Option<String>,
    #[serde(rename = "citedby-count")]
    pub cited_by: Option<String>,
    #[serde(rename = "subtypeDescription")]
    pub subtype: Option<String>,
    /// "deep learning | tuberculosis | screening"
    pub authkeywords: Option<String>,
    #[serde(default)]
    pub affiliation: Vec<Affiliation>,
    #[serde(default)]
    pub author: Vec<Author>,
    /// Present on the placeholder entry Scopus returns for an empty result set.
    pub error: Option<String>,
}

#[derive(Deserialize)]
pub struct Affiliation {
    pub affilname: Option<String>,
    #[serde(rename = "affiliation-city")]
    pub city: Option<String>,
    #[serde(rename = "affiliation-country")]
    pub country: Option<String>,
    /// Scopus affiliation id, a string of digits.
    #[serde(default)]
    pub afid: serde_json::Value,
}

#[derive(Deserialize)]
pub struct Author {
    pub authname: Option<String>,
    pub surname: Option<String>,
    #[serde(rename = "given-name")]
    pub given: Option<String>,
    /// Scopus author id, a string of digits.
    #[serde(default)]
    pub authid: serde_json::Value,
    /// Affiliation ids, a list of {"$": "60012345"} or a single one.
    #[serde(default)]
    pub afid: serde_json::Value,
}
