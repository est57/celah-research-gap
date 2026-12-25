//! The one way out to Crossref. Its public pool allows one list request at a time and one
//! per second, for searches, reference lists and retraction checks together.

use super::SERVICE;
use crate::error::{AppError, AppResult};
use crate::http;
use reqwest::header::{HeaderMap, RETRY_AFTER};
use reqwest::{RequestBuilder, Response, StatusCode};
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time::{sleep, sleep_until, Instant};

const GAP: Duration = Duration::from_millis(1_100);
/// Waits after a refused request; after the last one the error is reported.
const WAITS: [u64; 3] = [3, 10, 20];
const MAX_WAIT: u64 = 30;

/// When the previous request was answered. Held while a request runs, so they queue up.
static LAST: Mutex<Option<Instant>> = Mutex::const_new(None);

/// Seconds to wait: what the service asks for, within reason, otherwise the default.
fn wait_secs(headers: &HeaderMap, default: u64) -> u64 {
    let asked = headers.get(RETRY_AFTER).and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse::<u64>().ok());
    asked.map_or(default, |s| s.clamp(1, MAX_WAIT))
}

/// Crossref is throttling, or briefly down.
fn is_passing(status: StatusCode) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}

/// Sends a request in turn and returns only a successful answer. A lost connection or a
/// timeout is tried once more, a refusal a few times.
pub async fn send(req: RequestBuilder) -> AppResult<Response> {
    let mut last = LAST.lock().await;
    let mut waits = WAITS.iter();
    let mut lost = false;
    loop {
        if let Some(at) = *last {
            sleep_until(at + GAP).await;
        }
        let res = req.try_clone().ok_or(AppError::Internal)?.send().await;
        *last = Some(Instant::now());
        let res = match res {
            Err(_) if !lost => {
                lost = true;
                continue;
            }
            other => other?,
        };
        match waits.next() {
            Some(s) if is_passing(res.status()) => sleep(Duration::from_secs(wait_secs(res.headers(), *s))).await,
            _ => {
                http::check(&res, SERVICE)?;
                return Ok(res);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_requested_wait_within_reason() {
        let asked = |v: &str| HeaderMap::from_iter([(RETRY_AFTER, v.parse().unwrap())]);
        assert_eq!(wait_secs(&HeaderMap::new(), 3), 3);
        assert_eq!(wait_secs(&asked("7"), 3), 7);
        assert_eq!(wait_secs(&asked("0"), 3), 1);
        assert_eq!(wait_secs(&asked("86400"), 3), MAX_WAIT, "never hangs for a day");
        assert_eq!(wait_secs(&asked("Fri, 25 Dec 2026 11:05:41 GMT"), 3), 3);
    }

    #[test]
    fn tries_again_only_when_it_can_help() {
        assert!([429, 500, 503].iter().all(|s| is_passing(StatusCode::from_u16(*s).unwrap())));
        assert!([200, 400, 403, 404].iter().all(|s| !is_passing(StatusCode::from_u16(*s).unwrap())));
    }
}
