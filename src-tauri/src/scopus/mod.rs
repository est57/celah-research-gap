//! Scopus Search API (Elsevier). Needs the researcher's API key; full results also need
//! a Scopus subscription, recognised from the campus network or an institutional token.

mod convert;
mod json;
mod ref_parse;
pub mod refs;
mod model;
mod quota;
pub mod serial;
pub mod serial_parse;

use crate::db::papers::NewPaper;
use crate::error::{AppError, AppResult};
use crate::http;
use crate::search::SearchQuery;
use reqwest::StatusCode;

pub const SERVICE: &str = "Scopus";
const SEARCH_URL: &str = "https://api.elsevier.com/content/search/scopus";
/// Scopus serves at most 5,000 records of one query through start/count paging.
const MAX_START: u32 = 5_000;
const PAGE_PAUSE_MS: u64 = 150;

/// Records per request Elsevier allows for each view of the Search API with a subscription.
fn per_page(view: &str) -> u32 {
    if view == "COMPLETE" { 25 } else { 200 }
}

/// Records per request every service level accepts. A key without a subscription gets
/// status 400 when it asks for more.
const SAFE_PAGE: u32 = 25;

fn type_clause(doc_type: &str) -> Option<&'static str> {
    match doc_type {
        "article" => Some(" AND DOCTYPE(ar)"),
        "review" => Some(" AND DOCTYPE(re)"),
        "proceedings" => Some(" AND DOCTYPE(cp)"),
        "book-chapter" => Some(" AND DOCTYPE(ch)"),
        _ => None,
    }
}

/// The user's words go inside TITLE-ABS-KEY; brackets and braces are dropped so the text
/// cannot close the field early. AND, OR and quoted phrases keep working.
pub fn build_query(q: &SearchQuery) -> String {
    let text: String = q.text.chars().filter(|c| !matches!(c, '(' | ')' | '{' | '}' | '[' | ']')).collect();
    let mut query = format!("TITLE-ABS-KEY({}) AND PUBYEAR > {} AND PUBYEAR < {}", text.trim(), q.year_from - 1, q.year_to + 1);
    query.extend(q.doc_type.and_then(type_clause));
    query
}

/// `insttoken` is the institution token for use off campus, when the library issued one.
pub async fn search(client: &reqwest::Client, q: &SearchQuery, api_key: Option<&str>, insttoken: Option<&str>) -> AppResult<Vec<NewPaper>> {
    let key = api_key.ok_or_else(|| {
        AppError::Invalid(crate::tr!("isi kunci API Scopus di Pengaturan > Sumber data", "enter a Scopus API key in Settings > Data sources").into())
    })?;
    let (key, token) = (http::secret_header(key)?, insttoken.map(http::secret_header).transpose()?);
    let query = build_query(q);
    // COMPLETE gives abstracts and all authors; without that entitlement fall back to STANDARD.
    let mut view = "COMPLETE";
    let mut out = Vec::new();
    let mut start = 0;
    let mut limit: Option<u32> = None;
    while start < q.max_results.min(MAX_START) {
        if start > 0 {
            http::pause(PAGE_PAUSE_MS).await;
        }
        let count = limit.unwrap_or_else(|| per_page(view)).min(q.max_results - start).to_string();
        let mut req = client
            .get(SEARCH_URL)
            .header("X-ELS-APIKey", key.clone())
            .header("Accept", "application/json")
            .query(&[("query", query.as_str()), ("view", view), ("start", start.to_string().as_str()), ("count", count.as_str())]);
        if let Some(t) = &token {
            req = req.header("X-ELS-Insttoken", t.clone());
        }
        let res = req.send().await?;
        if res.status() == StatusCode::UNAUTHORIZED && view == "COMPLETE" && start == 0 {
            view = "STANDARD";
            continue;
        }
        if res.status() == StatusCode::FORBIDDEN {
            return Err(AppError::Http(crate::tr!(
                "Scopus menolak akses: kunci tidak terhubung ke langganan institusi. Gunakan jaringan kampus atau isi token institusi di Pengaturan.",
                "Scopus refused access: the key is not linked to an institutional subscription. Use the campus network or enter an institutional token in Settings."
            ).into()));
        }
        if res.status() == StatusCode::BAD_REQUEST && limit.is_none() && per_page(view) > SAFE_PAGE {
            limit = Some(SAFE_PAGE);
            continue;
        }
        if res.status() == StatusCode::TOO_MANY_REQUESTS {
            return Err(quota::error(res.headers()));
        }
        if matches!(res.status(), StatusCode::UNAUTHORIZED | StatusCode::SERVICE_UNAVAILABLE) {
            http::check(&res, SERVICE)?;
        }
        if !res.status().is_success() {
            return Err(quota::refused(res).await);
        }
        let page: model::Page = serde_json::from_slice(&http::body_limited(res, 8 * 1024 * 1024, SERVICE).await?)
            .map_err(|_| AppError::Http(crate::tr!("format respons Scopus tidak dikenali", "unrecognized Scopus response").into()))?;
        let total: u32 = page.results.total.as_deref().and_then(|t| t.parse().ok()).unwrap_or(0);
        let n = page.results.entry.len() as u32;
        out.extend(page.results.entry.into_iter().filter_map(convert::to_paper));
        start += n;
        if n == 0 || start >= total {
            break;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod live {
    /// Needs a real key, and the campus network or a token. Run with:
    /// CELAH_SCOPUS_KEY=... cargo test scopus::live -- --ignored --nocapture
    #[tokio::test]
    #[ignore]
    async fn fetches_real_records() {
        let key = std::env::var("CELAH_SCOPUS_KEY").unwrap();
        let token = std::env::var("CELAH_SCOPUS_TOKEN").ok();
        let q = super::SearchQuery { text: "tuberculosis deep learning".into(), year_from: 2022, year_to: 2025, doc_type: Some("article"), max_results: 30 };
        let papers = super::search(&crate::http::client().unwrap(), &q, Some(&key), token.as_deref()).await.unwrap();
        for p in papers.iter().take(5) {
            println!("{} | {} | {:?} | {} | {:?} | abstract {}", p.ext_id, p.title, p.year, p.authors, p.issn, p.abstract_text.is_some());
        }
        assert!(!papers.is_empty());
    }
}
