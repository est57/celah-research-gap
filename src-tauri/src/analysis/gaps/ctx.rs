//! Shared context of the gap detectors: the keyword network, citations and recency.

use super::evidence;
use crate::analysis::cooccur::Net;
use std::collections::HashMap;

const RECENT_YEARS: i32 = 3;
pub const ANCHOR_SHARE: f64 = 0.5;
/// Smaller collections are too thin to tell a search term from a large topic.
const ANCHOR_MIN_DOCS: usize = 20;

pub struct Ctx {
    pub net: Net,
    pub current_year: i32,
    cited: HashMap<i64, i64>,
    collection_recent: f64,
}

impl Ctx {
    pub fn new(net: Net, current_year: i32, cited: HashMap<i64, i64>) -> Ctx {
        let mut ctx = Ctx { net, current_year, cited, collection_recent: 0.0 };
        ctx.collection_recent = ctx.recent_share(&(0..ctx.net.years.len()).collect::<Vec<_>>());
        ctx
    }

    fn recent_share(&self, docs: &[usize]) -> f64 {
        let years: Vec<i32> = docs.iter().filter_map(|&d| self.net.years[d]).collect();
        self.recent_share_of(&years)
    }

    fn recent_share_of(&self, years: &[i32]) -> f64 {
        let recent = years.iter().filter(|&&y| y >= self.current_year - RECENT_YEARS && y < self.current_year).count();
        if years.is_empty() { 0.0 } else { recent as f64 / years.len() as f64 }
    }

    /// 0.5 means as recent as the whole collection; 1 means at least twice as recent.
    pub fn momentum(&self, docs: &[usize]) -> f64 {
        (self.recent_share(docs) / self.collection_recent.max(0.05)).min(2.0) / 2.0
    }

    /// The momentum in words: recent share of these documents against the collection.
    pub fn momentum_why(&self, docs: &[usize]) -> String {
        let years: Vec<i32> = docs.iter().filter_map(|&d| self.net.years[d]).collect();
        self.momentum_why_of(&years)
    }

    pub fn momentum_why_of(&self, years: &[i32]) -> String {
        let (from, to) = (self.current_year - RECENT_YEARS, self.current_year - 1);
        let (own, all) = (pct(self.recent_share_of(years)), pct(self.collection_recent));
        crate::tr!(
            format!("{own} dokumennya terbit pada {from}-{to}, dibandingkan {all} untuk seluruh koleksi"),
            format!("{own} of its documents appeared in {from}-{to}, against {all} for the collection")
        )
    }

    /// As `momentum`, for documents given by their publication years.
    pub fn momentum_of_years(&self, years: &[i32]) -> f64 {
        (self.recent_share_of(years) / self.collection_recent.max(0.05)).min(2.0) / 2.0
    }

    /// A keyword in more than half of the documents: usually the search term itself. On a
    /// one-topic collection every combination with it is trivial, so it never forms a gap.
    /// Two fields that each fill half of a collection are not anchors, and their meeting is a gap.
    pub fn is_anchor(&self, word: usize) -> bool {
        let n = self.net.years.len();
        n >= ANCHOR_MIN_DOCS && self.net.docs.get(word).is_some_and(|d| d.len() as f64 > ANCHOR_SHARE * n as f64)
    }

    pub fn is_anchor_label(&self, label: &str) -> bool {
        self.net.labels.iter().position(|l| l == label).is_some_and(|w| self.is_anchor(w))
    }

    /// An anchor, or a variant of one ("Mycobacterium tuberculosis" when "tuberculosis" is the
    /// search term): such keywords restate the collection's topic and cannot name the other side of a gap.
    pub fn anchor_like(&self, label: &str) -> bool {
        (0..self.net.labels.len()).filter(|&w| self.is_anchor(w)).any(|w| self.net.labels[w] == label || share_word(&self.net.labels[w], label))
    }

    /// Most cited documents among `docs`, as paper ids.
    pub fn top(&self, docs: &[usize], n: usize) -> Vec<i64> {
        evidence::top_docs(docs, &self.net.paper_ids, &self.net.years, &self.cited, n)
    }

    /// Newest documents among `docs`, as paper ids.
    pub fn newest(&self, docs: &[usize], n: usize) -> Vec<i64> {
        let mut list = docs.to_vec();
        list.sort_by(|&a, &b| self.net.years[b].cmp(&self.net.years[a]));
        list.into_iter().take(n).map(|d| self.net.paper_ids[d]).collect()
    }
}

fn pct(share: f64) -> String {
    format!("{}%", (share * 100.0).round())
}

/// Keywords sharing a main word ("tuberculosis detection" / "tuberculosis diagnosis")
/// are variants of one concept, not two fields that fail to meet.
pub fn share_word(a: &str, b: &str) -> bool {
    let words = |s: &str| -> Vec<String> {
        s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() >= 4).map(str::to_string).collect()
    };
    let wb = words(b);
    words(a).iter().any(|w| wb.contains(w))
}
