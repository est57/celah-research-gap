//! Reading Elsevier's 429 replies. A used-up weekly quota comes with
//! "X-ELS-Status: QUOTA_EXCEEDED" and "X-RateLimit-Reset" (Unix seconds); too many
//! requests per second come as a plain 429.

use crate::error::AppError;
use reqwest::header::HeaderMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// The user-facing error for a 429 reply with these headers.
pub fn error(headers: &HeaderMap) -> AppError {
    let text = |name: &str| headers.get(name).and_then(|v| v.to_str().ok());
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    explain(text("X-ELS-Status"), text("X-RateLimit-Reset"), now)
}

/// A failed request with the reason Elsevier gives in its "service-error" body, when
/// there is one.
pub async fn refused(res: reqwest::Response) -> AppError {
    let code = res.status().as_u16();
    let body = crate::http::body_limited(res, 64 * 1024, super::SERVICE).await.unwrap_or_default();
    let reason = reason(&body);
    if reason.as_deref().is_some_and(|r| r.contains("translating query")) {
        return AppError::Http(crate::tr!(
            "Scopus tidak dapat membaca kata kunci pencarian. Periksa pasangan tanda kutip dan tanda kurung, lalu coba kata kunci yang lebih sederhana.",
            "Scopus could not read the search keywords. Check that quotes and brackets are paired, then try simpler keywords."
        ).into());
    }
    let (id, en) = match &reason {
        Some(r) => (format!("Scopus membalas status {code}: {r}"), format!("Scopus returned status {code}: {r}")),
        None => (format!("Scopus membalas status {code}"), format!("Scopus returned status {code}")),
    };
    AppError::Http(crate::tr!(id, en))
}

fn reason(body: &[u8]) -> Option<String> {
    let json: serde_json::Value = serde_json::from_slice(body).ok()?;
    let status = &json["service-error"]["status"];
    let text = status["statusText"].as_str().or_else(|| status["statusCode"].as_str())?;
    Some(crate::text::clean(text, 200)).filter(|t| !t.is_empty())
}

fn explain(status: Option<&str>, reset: Option<&str>, now: u64) -> AppError {
    let quota = status.is_some_and(|s| s.contains("QUOTA_EXCEEDED"));
    let wait = reset.and_then(|r| r.trim().parse::<u64>().ok()).filter(|&r| r > now).map(|r| r - now);
    if !quota {
        return AppError::Http(crate::tr!(
            "Permintaan ke Scopus terlalu cepat. Tunggu sebentar lalu jalankan lagi.",
            "Requests to Scopus came too fast. Wait a moment and run it again."
        ).into());
    }
    let msg = match wait.map(span) {
        Some((id, en)) => crate::tr!(
            format!("Kuota mingguan kunci API Scopus sudah habis. Kuota pulih dalam sekitar {id}."),
            format!("The weekly quota of the Scopus API key is used up. It resets in about {en}.")
        ),
        None => crate::tr!(
            "Kuota mingguan kunci API Scopus sudah habis. Kuota pulih tujuh hari setelah periode kuota dimulai.".to_string(),
            "The weekly quota of the Scopus API key is used up. It resets seven days after the quota period began.".to_string()
        ),
    };
    AppError::Http(msg)
}

/// A wait in seconds as (Indonesian, English) text in minutes, hours or days, rounded up.
fn span(secs: u64) -> (String, String) {
    let (n, id, en) = match secs.div_ceil(60) {
        m if m < 60 => (m, "menit", "minute"),
        _ => match secs.div_ceil(3600) {
            h if h < 48 => (h, "jam", "hour"),
            _ => (secs.div_ceil(86_400), "hari", "day"),
        },
    };
    let plural = if n == 1 { "" } else { "s" };
    (format!("{n} {id}"), format!("{n} {en}{plural}"))
}

#[cfg(test)]
mod tests {
    use super::{explain, reason, span};

    #[test]
    fn reads_the_reason_elsevier_gives() {
        let body = br#"{"service-error":{"status":{"statusCode":"INVALID_INPUT","statusText":"Exceeds the maximum number allowed for the service level"}}}"#;
        assert_eq!(reason(body).as_deref(), Some("Exceeds the maximum number allowed for the service level"));
        assert_eq!(reason(b"<html>"), None);
    }

    #[test]
    fn tells_quota_from_throttling_and_says_when_it_resets() {
        let now = 1_700_000_000;
        let reset = (now + 5 * 3600).to_string();
        let quota = explain(Some("QUOTA_EXCEEDED - Quota Exceeded"), Some(&reset), now).to_string();
        assert!(quota.contains("5"), "{quota}");
        let no_reset = explain(Some("QUOTA_EXCEEDED - Quota Exceeded"), None, now).to_string();
        assert!(!no_reset.contains("5"), "{no_reset}");
        let past = explain(Some("QUOTA_EXCEEDED"), Some("1"), now).to_string();
        assert_eq!(past, no_reset, "a reset time already passed is ignored");
        let fast = explain(None, Some(&reset), now).to_string();
        assert_ne!(fast, quota);
    }

    #[test]
    fn rounds_waits_up_to_minutes_hours_or_days() {
        assert_eq!(span(30), ("1 menit".into(), "1 minute".into()));
        assert_eq!(span(3540).1, "59 minutes");
        assert_eq!(span(3599).1, "1 hour");
        assert_eq!(span(3601).1, "2 hours");
        assert_eq!(span(3 * 86_400).1, "3 days");
    }
}
