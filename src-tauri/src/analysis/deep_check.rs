//! Deep check of a gap: passages that support or challenge it, and how feasible it is
//! to research (data, methods, competition). Quotes from the AI are kept only when they
//! appear in the passage, and the feasibility score is computed here from counts.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Passage {
    /// "fulltext" (Semantic Scholar snippet), "recent" (new paper abstract) or "collection".
    pub source: String,
    pub title: String,
    pub year: Option<i32>,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Evidence {
    pub source: String,
    pub title: String,
    pub year: Option<i32>,
    /// "supports" (still open), "challenges" (already addressed) or "neutral".
    pub stance: String,
    pub quote: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Part {
    pub label: String,
    pub value: f64,
    pub why: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DeepCheck {
    /// "open", "partly" or "answered".
    pub verdict: String,
    pub summary: String,
    pub evidence: Vec<Evidence>,
    pub feasibility: f64,
    pub parts: Vec<Part>,
    pub methods: Vec<String>,
    pub datasets: Vec<String>,
    pub public_datasets: Vec<String>,
    pub recent_matching: usize,
    pub fulltext_used: bool,
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// The quote with ellipses removed must occur in the passage (ignoring case and spacing).
pub fn quote_is_real(quote: &str, passage: &str) -> bool {
    let p = squash(passage);
    let pieces: Vec<String> = quote.split("...").map(squash).filter(|q| q.chars().count() >= 12).collect();
    !pieces.is_empty() && pieces.iter().all(|q| p.contains(q.as_str()))
}

/// Feasibility in 0..1 from public datasets named, methods in use and recent competition.
pub fn feasibility(public: usize, datasets: usize, methods: usize, recent_matching: usize) -> (f64, Vec<Part>) {
    let tr = |id: String, en: String| crate::tr!(id, en);
    let data = (public as f64 / 2.0).min(1.0).max(if datasets > 0 { 0.3 } else { 0.0 });
    let method = (methods as f64 / 4.0).min(1.0);
    let room = 1.0 - (recent_matching as f64 / 10.0).min(1.0);
    let parts = vec![
        Part { label: tr("Data".into(), "Data".into()), value: data, why: tr(format!("{public} dataset publik dari {datasets} dataset yang disebut di abstrak terkait"), format!("{public} public datasets and {datasets} datasets named in related abstracts")) },
        Part { label: tr("Metode".into(), "Methods".into()), value: method, why: tr(format!("{methods} metode yang sudah digunakan pada topik ini dapat menjadi titik awal"), format!("{methods} methods already used on this topic can serve as a starting point")) },
        Part { label: tr("Ruang".into(), "Room".into()), value: room, why: tr(format!("{recent_matching} paper dalam 12 bulan terakhir sudah membahas kombinasi ini"), format!("{recent_matching} papers from the last 12 months contain all its terms")) },
    ];
    let score = ((data * 0.35 + method * 0.25 + room * 0.4) * 100.0).round() / 100.0;
    (score, parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_quotes_found_in_the_passage() {
        let p = "Federated learning on microcontrollers remains largely unexplored due to memory limits.";
        assert!(quote_is_real("federated learning on  microcontrollers remains largely unexplored", p));
        assert!(quote_is_real("Federated learning on microcontrollers ... due to memory limits", p));
        assert!(!quote_is_real("federated learning is solved on microcontrollers", p));
        assert!(!quote_is_real("short", p));
    }

    #[test]
    fn scores_feasibility_from_counts() {
        let (s, parts) = feasibility(2, 3, 4, 0);
        assert_eq!((s, parts.len()), (1.0, 3));
        let (s, _) = feasibility(0, 0, 0, 10);
        assert_eq!(s, 0.0);
        assert!(feasibility(0, 1, 2, 5).0 > 0.2);
    }
}
