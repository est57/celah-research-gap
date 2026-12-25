//! Retractions and expressions of concern of stored documents, looked up in Crossref by
//! DOI. Crossref lists them under `updated-by`, from publishers and from Retraction Watch.

use super::refs::BATCH;
use super::{gate, SERVICE, WORKS_URL};
use crate::error::{AppError, AppResult};
use crate::http;
use crate::openalex::refs::filter_safe_doi;
use crate::text::normalize_doi;
use serde::Deserialize;

/// `source` of the updates that come from Retraction Watch.
const WATCH: &str = "retraction-watch";
const MAX_BODY: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    /// "retracted" or "concern".
    pub status: &'static str,
    pub doi: Option<String>,
    /// ISO date (YYYY-MM-DD) of the notice.
    pub date: Option<String>,
}

#[derive(Deserialize)]
struct Page {
    message: Message,
}

#[derive(Deserialize)]
struct Message {
    items: Option<Vec<Item>>,
}

#[derive(Deserialize)]
struct Item {
    #[serde(rename = "DOI")]
    doi: Option<String>,
    title: Option<Vec<String>>,
    #[serde(rename = "updated-by")]
    updated_by: Option<Vec<Update>>,
    #[serde(rename = "update-to")]
    update_to: Option<Vec<Update>>,
}

#[derive(Deserialize)]
struct Update {
    #[serde(rename = "DOI")]
    doi: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    source: Option<String>,
    updated: Option<Updated>,
}

#[derive(Deserialize)]
struct Updated {
    #[serde(rename = "date-time")]
    date_time: Option<String>,
}

/// Corrections, errata and new versions are not a warning, so they give None.
fn status_of(kind: &str) -> Option<&'static str> {
    match kind.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "retraction" | "withdrawal" | "removal" => Some("retracted"),
        "expression_of_concern" | "partial_retraction" => Some("concern"),
        _ => None,
    }
}

fn iso_date(u: &Update) -> Option<String> {
    let day: String = u.updated.as_ref()?.date_time.as_deref()?.chars().take(10).collect();
    let ok = day.len() == 10 && day.char_indices().all(|(i, c)| if i == 4 || i == 7 { c == '-' } else { c.is_ascii_digit() });
    ok.then_some(day)
}

/// Some publishers register a retraction in both directions, which makes the notice itself
/// look retracted by the article it is about. Retraction Watch or a "RETRACTED" title settles it.
fn is_backlink(u: &Update, item: &Item) -> bool {
    let doi = u.doi.as_deref().and_then(normalize_doi);
    let about = || item.update_to.iter().flatten();
    let is_notice = about().any(|t| t.kind.as_deref().and_then(status_of).is_some());
    let points_back = about().any(|t| t.doi.as_deref().and_then(normalize_doi) == doi);
    let marked = item.title.iter().flatten().any(|t| t.trim_start().to_lowercase().starts_with("retracted"));
    doi.is_some() && !marked && u.source.as_deref() != Some(WATCH) && is_notice && points_back
}

/// The most serious notice; among equals the one Retraction Watch names, then the earliest.
fn worst(item: &Item) -> Option<Notice> {
    item.updated_by
        .iter()
        .flatten()
        .filter(|u| !is_backlink(u, item))
        .filter_map(|u| Some((u.source.as_deref() == Some(WATCH), Notice { status: status_of(u.kind.as_deref()?)?, doi: u.doi.as_deref().and_then(normalize_doi), date: iso_date(u) })))
        .min_by_key(|(watch, n)| (n.status != "retracted", !watch, n.date.is_none(), n.date.clone()))
        .map(|(_, n)| n)
}

fn parse(body: &[u8]) -> AppResult<Vec<(String, Option<Notice>)>> {
    let page: Page = serde_json::from_slice(body)
        .map_err(|_| AppError::Http(crate::tr!("format respons Crossref tidak dikenali", "unrecognized Crossref response").into()))?;
    Ok(page.message.items.unwrap_or_default().into_iter()
        .filter_map(|i| Some((i.doi.as_deref().and_then(normalize_doi)?, worst(&i))))
        .collect())
}

/// Crossref refuses a whole request over one DOI not shaped like "10.1234/suffix", so such
/// DOIs must not be asked.
pub fn askable(doi: &str) -> bool {
    let Some((prefix, suffix)) = doi.strip_prefix("10.").and_then(|d| d.split_once('/')) else { return false };
    let digits = prefix.split('.').next().unwrap_or_default();
    filter_safe_doi(doi) && !suffix.is_empty() && digits.len() >= 4 && prefix.split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// (DOI, notice) for each DOI Crossref knows; DOIs registered elsewhere are left out.
pub async fn by_doi(client: &reqwest::Client, dois: &[String]) -> AppResult<Vec<(String, Option<Notice>)>> {
    if dois.is_empty() || dois.len() > BATCH || !dois.iter().all(|d| askable(d)) {
        return Err(AppError::Internal);
    }
    let filter = dois.iter().map(|d| format!("doi:{d}")).collect::<Vec<_>>().join(",");
    let rows = dois.len().to_string();
    let query = [("filter", filter.as_str()), ("select", "DOI,title,updated-by,update-to"), ("rows", rows.as_str())];
    let res = gate::send(client.get(WORKS_URL).query(&query)).await?;
    parse(&http::body_limited(res, MAX_BODY, SERVICE).await?)
}

#[cfg(test)]
#[path = "retractions_tests.rs"]
mod tests;
