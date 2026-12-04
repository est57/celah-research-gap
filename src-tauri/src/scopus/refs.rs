//! Reference lists from the Scopus Abstract Retrieval API, REF view. The view is
//! restricted by Elsevier entitlements: it needs an institutional subscription, seen
//! from the campus network or through an institutional token.

use super::ref_parse::parse;
use super::SERVICE;
use crate::error::{AppError, AppResult};
use crate::http;
use crate::import::limits::MAX_REFS;
use reqwest::header::HeaderValue;
use reqwest::StatusCode;
use std::collections::BTreeMap;

const ABSTRACT_URL: &str = "https://api.elsevier.com/content/abstract/eid/";
/// Upper bound on requests for one document, whatever page size the service uses.
const MAX_PAGES: usize = 60;
const PAGE_PAUSE_MS: u64 = 150;

pub struct Creds {
    pub key: HeaderValue,
    pub token: Option<HeaderValue>,
}

impl Creds {
    pub fn new(key: &str, token: Option<&str>) -> AppResult<Self> {
        Ok(Creds { key: http::secret_header(key)?, token: token.map(http::secret_header).transpose()? })
    }
}

fn denied() -> AppError {
    AppError::Http(crate::tr!(
        "Scopus menolak permintaan daftar rujukan. Akses ini memerlukan langganan Scopus institusi: gunakan jaringan kampus atau isi token institusi di Pengaturan.",
        "Scopus refused the reference list request. This access needs an institutional Scopus subscription: use the campus network or enter an institutional token in Settings."
    ).into())
}

/// The reference texts of one document, in list order. An EID that Scopus does not know
/// gives an empty list; refused access and other failures are errors.
pub async fn fetch(client: &reqwest::Client, eid: &str, creds: &Creds) -> AppResult<Vec<String>> {
    let eid = super::convert::eid(eid).ok_or_else(|| AppError::Invalid(crate::tr!("EID Scopus tidak valid", "invalid Scopus EID").into()))?;
    let url = format!("{ABSTRACT_URL}{eid}");
    let mut found: BTreeMap<usize, String> = BTreeMap::new();
    // The first page starts where the service starts; later pages ask from the last
    // position seen, so an overlap of one is dropped and nothing is skipped whether
    // `startref` counts from 0 or from 1.
    let mut start: Option<usize> = None;
    let mut last = 0;
    for page_no in 0..MAX_PAGES {
        if page_no > 0 {
            http::pause(PAGE_PAUSE_MS).await;
        }
        let mut req = client.get(&url).header("X-ELS-APIKey", creds.key.clone()).header("Accept", "application/json").query(&[("view", "REF")]);
        if let Some(s) = start {
            req = req.query(&[("startref", s.to_string())]);
        }
        if let Some(t) = &creds.token {
            req = req.header("X-ELS-Insttoken", t.clone());
        }
        let res = req.send().await?;
        match res.status() {
            StatusCode::NOT_FOUND => return Ok(Vec::new()),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => return Err(denied()),
            StatusCode::TOO_MANY_REQUESTS => return Err(super::quota::error(res.headers())),
            StatusCode::SERVICE_UNAVAILABLE => http::check(&res, SERVICE)?,
            s if !s.is_success() => return Err(super::quota::refused(res).await),
            _ => {}
        }
        let body = http::body_limited(res, 8 * 1024 * 1024, SERVICE).await?;
        let json: serde_json::Value = serde_json::from_slice(&body)
            .map_err(|_| AppError::Http(crate::tr!("format respons Scopus tidak dikenali", "unrecognized Scopus response").into()))?;
        let page = parse(&json, last);
        for (pos, raw) in page.items {
            found.entry(pos).or_insert(raw);
        }
        // Page on while positions advance: also through pages whose references give no
        // text, and when the response leaves out the total.
        let Some(page_last) = page.last.filter(|&l| l > last) else { break };
        last = page_last;
        if page.total.is_some_and(|t| last >= t) || found.len() >= MAX_REFS {
            break;
        }
        start = Some(last);
    }
    Ok(found.into_values().take(MAX_REFS).collect())
}

#[cfg(test)]
mod live {
    /// Needs a real key and an entitled network or token. Run with:
    /// CELAH_SCOPUS_KEY=... CELAH_SCOPUS_EID=2-s2.0-... cargo test scopus::refs::live -- --ignored --nocapture
    #[tokio::test]
    #[ignore]
    async fn fetches_real_references() {
        let key = std::env::var("CELAH_SCOPUS_KEY").unwrap();
        let token = std::env::var("CELAH_SCOPUS_TOKEN").ok();
        let eid = std::env::var("CELAH_SCOPUS_EID").unwrap();
        let creds = super::Creds::new(&key, token.as_deref()).unwrap();
        let refs = super::fetch(&crate::http::client().unwrap(), &eid, &creds).await.unwrap();
        for r in refs.iter().take(5) {
            println!("{r}");
        }
        println!("{} references", refs.len());
        assert!(!refs.is_empty());
    }
}
