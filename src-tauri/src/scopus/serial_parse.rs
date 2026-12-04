//! Serial Title API response (application/json) read into the journal metrics Celah
//! stores. The quartile is derived from the best CiteScore percentile across the
//! journal's subject areas, the way Scopus defines CiteScore quartiles (Q1 = 75-99).

use super::json::{many, number, text};
use serde_json::Value;

#[derive(Debug, Default, PartialEq)]
pub struct Serial {
    pub title: Option<String>,
    pub source_id: Option<String>,
    /// ISSNs Scopus lists for the title, eight characters without the hyphen.
    pub issns: Vec<String>,
    pub citescore: Option<f64>,
    pub citescore_year: Option<i32>,
    pub snip: Option<f64>,
    pub sjr: Option<f64>,
    /// Year of the SJR (or else SNIP) value.
    pub metric_year: Option<i32>,
    pub percentile: Option<i64>,
    pub quartile: Option<String>,
    /// "Computer Science (all); Medicine (miscellaneous)".
    pub subjects: Option<String>,
}

/// The first entry of the response, or None when Scopus returned no usable entry.
pub fn parse(json: &Value) -> Option<Serial> {
    let entry = *many(&json["serial-metadata-response"]["entry"]).first()?;
    if !entry["error"].is_null() {
        return None;
    }
    let issns: Vec<String> = ["prism:issn", "prism:eIssn"].iter().filter_map(|k| text(&entry[*k])).filter_map(|i| issn(&i)).collect();
    let subjects: Vec<String> = many(&entry["subject-area"]).into_iter().filter_map(text).take(30).collect();
    let (sjr_year, sjr) = latest(&entry["SJRList"]["SJR"]);
    let (snip_year, snip) = latest(&entry["SNIPList"]["SNIP"]);
    let cs = &entry["citeScoreYearInfoList"];
    let citescore_year = text(&cs["citeScoreCurrentMetricYear"]).and_then(|y| y.parse().ok());
    let percentile = citescore_year.and_then(|y| best_percentile(cs, y));
    let serial = Serial {
        title: text(&entry["dc:title"]),
        source_id: text(&entry["source-id"]),
        issns,
        citescore: number(&cs["citeScoreCurrentMetric"]),
        citescore_year,
        snip,
        sjr,
        metric_year: sjr_year.or(snip_year),
        percentile,
        quartile: percentile.map(quartile),
        subjects: (!subjects.is_empty()).then(|| subjects.join("; ")),
    };
    (serial.title.is_some() || !serial.issns.is_empty()).then_some(serial)
}

/// "0036-1984" or "00361984" -> "00361984"; anything else is rejected.
pub fn issn(raw: &str) -> Option<String> {
    let s: String = raw.chars().filter(|c| *c != '-').collect::<String>().to_uppercase();
    let ok = s.len() == 8 && s[..7].chars().all(|c| c.is_ascii_digit()) && s[7..].chars().all(|c| c.is_ascii_digit() || c == 'X');
    ok.then_some(s)
}

/// (year, value) of the most recent year in a {"@year", "$"} list.
fn latest(list: &Value) -> (Option<i32>, Option<f64>) {
    many(list)
        .into_iter()
        .filter_map(|v| Some((text(&v["@year"])?.parse::<i32>().ok()?, number(v)?)))
        .max_by_key(|(y, _)| *y)
        .map_or((None, None), |(y, v)| (Some(y), Some(v)))
}

/// Highest subject percentile of the "all" document types row in `year`.
fn best_percentile(cs: &Value, year: i32) -> Option<i64> {
    let info = many(&cs["citeScoreYearInfo"]).into_iter().find(|i| text(&i["@year"]).and_then(|y| y.parse().ok()) == Some(year))?;
    many(&info["citeScoreInformationList"])
        .into_iter()
        .flat_map(|l| many(&l["citeScoreInfo"]))
        .filter(|c| text(&c["docType"]).is_none_or(|d| d == "all"))
        .flat_map(|c| many(&c["citeScoreSubjectRank"]))
        .filter_map(|r| text(&r["percentile"])?.parse::<i64>().ok())
        .filter(|p| (0..=100).contains(p))
        .max()
}

pub fn quartile(percentile: i64) -> String {
    match percentile {
        p if p >= 75 => "Q1",
        p if p >= 50 => "Q2",
        p if p >= 25 => "Q3",
        _ => "Q4",
    }
    .to_string()
}

#[cfg(test)]
#[path = "serial_tests.rs"]
mod tests;
