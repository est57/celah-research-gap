//! Journal metrics from the Scopus Serial Title API: CiteScore with subject percentiles,
//! SJR, SNIP and subject areas, looked up by ISSN.

use super::refs::Creds;
use super::serial_parse::{issn, parse, Serial};
use super::SERVICE;
use crate::error::{AppError, AppResult};
use crate::http;
use reqwest::StatusCode;

const TITLE_URL: &str = "https://api.elsevier.com/content/serial/title/issn/";

/// The CITESCORE view adds subject percentiles; a key without that view gets STANDARD.
pub struct Lookup {
    view: &'static str,
}

impl Default for Lookup {
    fn default() -> Self {
        Lookup { view: "CITESCORE" }
    }
}

fn denied() -> AppError {
    AppError::Http(crate::tr!(
        "Scopus menolak permintaan metrik jurnal. Periksa kunci API Scopus di Pengaturan, atau gunakan jaringan kampus atau token institusi.",
        "Scopus refused the journal metrics request. Check the Scopus API key in Settings, or use the campus network or an institutional token."
    ).into())
}

impl Lookup {
    /// Metrics of the journal with this ISSN; None when Scopus does not know it.
    pub async fn fetch(&mut self, client: &reqwest::Client, raw_issn: &str, creds: &Creds) -> AppResult<Option<Serial>> {
        let issn = issn(raw_issn).ok_or_else(|| AppError::Invalid(crate::tr!("ISSN tidak valid", "invalid ISSN").into()))?;
        let url = format!("{TITLE_URL}{issn}");
        loop {
            let mut req = client.get(&url).header("X-ELS-APIKey", creds.key.clone()).header("Accept", "application/json").query(&[("view", self.view)]);
            if let Some(t) = &creds.token {
                req = req.header("X-ELS-Insttoken", t.clone());
            }
            let res = req.send().await?;
            match res.status() {
                StatusCode::NOT_FOUND => return Ok(None),
                StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN if self.view == "CITESCORE" => {
                    self.view = "STANDARD";
                    continue;
                }
                StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => return Err(denied()),
                StatusCode::TOO_MANY_REQUESTS => return Err(super::quota::error(res.headers())),
                StatusCode::SERVICE_UNAVAILABLE => http::check(&res, SERVICE)?,
            s if !s.is_success() => return Err(super::quota::refused(res).await),
            _ => {}
            }
            let body = http::body_limited(res, 4 * 1024 * 1024, SERVICE).await?;
            let json: serde_json::Value = serde_json::from_slice(&body)
                .map_err(|_| AppError::Http(crate::tr!("format respons Scopus tidak dikenali", "unrecognized Scopus response").into()))?;
            return Ok(parse(&json));
        }
    }
}

#[cfg(test)]
mod live {
    /// Run with: CELAH_SCOPUS_KEY=... cargo test scopus::serial::live -- --ignored --nocapture
    #[tokio::test]
    #[ignore]
    async fn fetches_real_journal_metrics() {
        let key = std::env::var("CELAH_SCOPUS_KEY").unwrap();
        let token = std::env::var("CELAH_SCOPUS_TOKEN").ok();
        let creds = super::Creds::new(&key, token.as_deref()).unwrap();
        let mut lookup = super::Lookup::default();
        let s = lookup.fetch(&crate::http::client().unwrap(), "0925-2312", &creds).await.unwrap().unwrap();
        println!("view {} -> {s:?}", lookup.view);
        assert!(s.title.is_some());
    }
}
