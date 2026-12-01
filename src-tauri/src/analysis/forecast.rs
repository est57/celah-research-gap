//! Forecast of keyword trends from each keyword's share of the collection per year: a
//! log-linear fit over the last complete years in which the collection has enough papers,
//! projected two years ahead with a 90% prediction interval. Shares are used rather than
//! counts, so a search that simply found more recent papers does not make every topic
//! look rising. Papers that are cited unusually fast give an early signal.

use super::cooccur::Net;
use serde::Serialize;
use std::collections::HashMap;

const WINDOW: i32 = 6;
const MIN_DOCS: usize = 6;
const MIN_YEARS: usize = 4;
const SHOWN: usize = 40;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Projection {
    pub year: i32,
    /// Share of the year's papers (0..1).
    pub share: f64,
    pub low: f64,
    pub high: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeywordForecast {
    pub label: String,
    pub documents: usize,
    pub years: Vec<i32>,
    pub counts: Vec<i64>,
    /// Share of each year's papers that carry the keyword.
    pub shares: Vec<f64>,
    pub next: Vec<Projection>,
    /// Yearly change of the share, e.g. 0.25 = the share grows 25% a year.
    pub growth: f64,
    /// Citations per year of its recent papers, against the collection's recent papers.
    pub citation_ratio: f64,
    /// "rising", "early", "stable" or "falling".
    pub status: &'static str,
    /// False when the next year's range spans more than six times its low end: too few
    /// papers per year for a firm forecast.
    pub confident: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Forecast {
    pub from: i32,
    pub to: i32,
    /// Papers per year in the window, for context.
    pub totals: Vec<i64>,
    pub keywords: Vec<KeywordForecast>,
}

/// Least squares of `ys` on their index: (intercept, slope, residual sd, Sxx).
pub fn fit(ys: &[f64]) -> (f64, f64, f64, f64) {
    let n = ys.len() as f64;
    let tbar = (n - 1.0) / 2.0;
    let ybar = ys.iter().sum::<f64>() / n;
    let sxx: f64 = (0..ys.len()).map(|t| (t as f64 - tbar).powi(2)).sum();
    let sxy: f64 = ys.iter().enumerate().map(|(t, y)| (t as f64 - tbar) * (y - ybar)).sum();
    let b = if sxx > 0.0 { sxy / sxx } else { 0.0 };
    let a = ybar - b * tbar;
    let sse: f64 = ys.iter().enumerate().map(|(t, y)| (y - a - b * t as f64).powi(2)).sum();
    let sd = if n > 2.0 { (sse / (n - 2.0)).sqrt() } else { 0.0 };
    (a, b, sd, sxx)
}

/// Fitted value and 90% prediction interval at index `t`, mapped back through exp.
fn project(ys: &[f64], t: f64) -> (f64, f64, f64) {
    let (a, b, sd, sxx) = fit(ys);
    let n = ys.len() as f64;
    let tbar = (n - 1.0) / 2.0;
    let spread = 1.645 * sd * (1.0 + 1.0 / n + (t - tbar).powi(2) / sxx.max(1e-9)).sqrt();
    let at = |x: f64| x.exp().min(1.0);
    (at(a + b * t), at(a + b * t - spread), at(a + b * t + spread))
}

/// The forecast for the collection `conn` can see, over its better-filled keyword field.
pub fn from_conn(conn: &rusqlite::Connection) -> crate::error::AppResult<Forecast> {
    let net = super::cooccur::build(conn, super::cooccur::best_field(conn)?, 250)?;
    let mut stmt = conn.prepare("SELECT id, cited_by FROM papers")?;
    let cited: HashMap<i64, i64> = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
    Ok(compute(&net, &cited, super::current_year(conn)?))
}

pub fn compute(net: &Net, cited: &HashMap<i64, i64>, current_year: i32) -> Forecast {
    let last = current_year - 1;
    let count_in = |docs: &mut dyn Iterator<Item = usize>, y: i32| docs.filter(|&d| net.years[d] == Some(y)).count() as f64;
    // Years where the collection is too thin (the search did not reach them) are left out.
    let raw: Vec<(i32, f64)> = (last - WINDOW + 1..=last).map(|y| (y, count_in(&mut (0..net.years.len()), y))).collect();
    let peak = raw.iter().map(|r| r.1).fold(0.0, f64::max);
    let years: Vec<i32> = raw.iter().skip_while(|r| r.1 < (peak * 0.05).max(5.0)).map(|r| r.0).collect();
    let totals: Vec<f64> = years.iter().map(|y| raw.iter().find(|r| r.0 == *y).map_or(0.0, |r| r.1)).collect();
    let (from, to) = (years.first().copied().unwrap_or(last), last);
    if years.len() < MIN_YEARS {
        return Forecast { from, to, totals: totals.iter().map(|t| *t as i64).collect(), keywords: Vec::new() };
    }
    // Citations per year since publication, for papers of the last two complete years.
    let speed = |docs: &mut dyn Iterator<Item = usize>| {
        let v: Vec<f64> = docs.filter(|&d| net.years[d].is_some_and(|y| y >= to - 1 && y <= to))
            .map(|d| *cited.get(&net.paper_ids[d]).unwrap_or(&0) as f64 / (current_year - net.years[d].unwrap_or(to)) as f64).collect();
        if v.is_empty() { None } else { Some(v.iter().sum::<f64>() / v.len() as f64) }
    };
    let all_speed = speed(&mut (0..net.years.len())).unwrap_or(0.0).max(0.1);
    let mut out: Vec<KeywordForecast> = (0..net.labels.len()).filter_map(|w| {
        let counts: Vec<f64> = years.iter().map(|&y| count_in(&mut net.docs[w].iter().copied(), y)).collect();
        if (counts.iter().sum::<f64>() as usize) < MIN_DOCS || counts.iter().filter(|c| **c > 0.0).count() < 3 { return None; }
        let ys: Vec<f64> = counts.iter().zip(&totals).map(|(c, n)| ((c + 0.5) / (n + 1.0)).ln()).collect();
        let growth = fit(&ys).1.exp() - 1.0;
        let citation_ratio = speed(&mut net.docs[w].iter().copied()).map_or(0.0, |s| s / all_speed);
        let status = if growth >= 0.15 { "rising" } else if growth <= -0.15 { "falling" } else if citation_ratio >= 1.5 { "early" } else { "stable" };
        let next: Vec<Projection> = (1..=2).map(|k| { let (share, low, high) = project(&ys, (years.len() - 1 + k) as f64); Projection { year: to + k as i32, share, low, high } }).collect();
        let confident = next.first().is_some_and(|p| p.high <= 6.0 * p.low.max(0.001));
        let shares = counts.iter().zip(&totals).map(|(c, n)| if *n > 0.0 { c / n } else { 0.0 }).collect();
        Some(KeywordForecast { label: net.labels[w].clone(), documents: net.docs[w].len(), years: years.clone(), counts: counts.iter().map(|c| *c as i64).collect(), shares, next, growth, citation_ratio, status, confident })
    }).collect();
    let rank = |s: &str| match s { "rising" => 0, "early" => 1, "stable" => 2, _ => 3 };
    out.sort_by(|a, b| rank(a.status).cmp(&rank(b.status)).then(b.confident.cmp(&a.confident)).then(if a.status == "falling" { a.growth.total_cmp(&b.growth) } else { b.growth.total_cmp(&a.growth) }));
    let falling = out.iter().filter(|k| k.status == "falling").count().min(8);
    let keep_up = SHOWN - falling;
    let (up, down): (Vec<_>, Vec<_>) = out.into_iter().partition(|k| k.status != "falling");
    let mut keywords: Vec<KeywordForecast> = up.into_iter().take(keep_up).collect();
    keywords.extend(down.into_iter().take(falling));
    Forecast { from, to, totals: totals.iter().map(|t| *t as i64).collect(), keywords }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_growth_and_projects_with_an_interval() {
        let ys: Vec<f64> = [0.01f64, 0.02, 0.04, 0.08].iter().map(|s| s.ln()).collect();
        let (_, b, sd, _) = fit(&ys);
        assert!((b - 2f64.ln()).abs() < 1e-9 && sd < 1e-9, "the share doubles every year");
        let noisy: Vec<f64> = [0.02f64, 0.03, 0.02, 0.04, 0.03, 0.05].iter().map(|s| s.ln()).collect();
        let (share, low, high) = project(&noisy, 6.0);
        assert!(low <= share && share <= high && share > 0.03 && high <= 1.0);
        assert_eq!(fit(&[1.0; 6]).1, 0.0);
    }
}
