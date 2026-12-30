//! Emerging and niche themes from the thematic map.

use super::model::{part, slug, Draft, EvidenceRef, Kind, Signal};
use super::meeting;
use super::Ctx;
use crate::lang::decimal;
use crate::tr;
use crate::analysis::thematic::{self, Theme};
use std::collections::HashMap;

const MIN_PER_THOUSAND: u32 = 5;
const LABELS: usize = 3;
/// A theme carried by one or two documents is noise, not a research direction.
const MIN_DOCS: usize = 3;

fn docs_of(ctx: &Ctx, theme: &Theme, index: &HashMap<&str, usize>) -> Vec<usize> {
    let mut d: Vec<usize> = theme
        .words
        .iter()
        .filter_map(|w| index.get(w.label.as_str()))
        .flat_map(|&i| ctx.net.docs[i].iter().copied())
        .collect();
    d.sort_unstable();
    d.dedup();
    d
}

pub fn detect(ctx: &Ctx) -> Vec<Draft> {
    let map = thematic::compute(&ctx.net, MIN_PER_THOUSAND, LABELS, ctx.current_year);
    let index: HashMap<&str, usize> = ctx.net.labels.iter().enumerate().map(|(i, l)| (l.as_str(), i)).collect();
    let period = format!("{}-{}", map.recent_from, map.recent_to);
    let pct = |v: f64| format!("{:.0}%", v * 100.0);
    // The gap is the missing link to the main themes, so verification looks for
    // papers that combine this theme with the leading motor theme.
    // Search terms present in most documents are skipped: "X and TinyML" says nothing on a
    // TinyML collection, so the gap pairs the theme with the main theme's own topic.
    let first_topic = |words: &[thematic::ThemeWord]| words.iter().find(|w| !ctx.is_anchor_label(&w.label)).map(|w| w.label.clone());
    let mut mains: Vec<&Theme> = map.themes.iter().filter(|m| m.quadrant == "motor").collect();
    mains.sort_by_key(|m| std::cmp::Reverse(m.frequency));
    if let Some(central) = map.themes.iter().max_by(|a, b| a.x.total_cmp(&b.x)) { mains.push(central); }
    // Candidates for the main theme's topic, best first, without variants of the search term.
    let main_topics: Vec<String> = mains.iter().flat_map(|m| m.words.iter()).map(|w| w.label.clone()).filter(|l| !ctx.anchor_like(l)).collect();
    let mut out = Vec::new();
    for t in &map.themes {
        // A small margin keeps themes that merely match the collection's pace out of the list.
        let emerging = t.quadrant == "emerging" && t.recent_share > map.collection_recent_share + 0.05;
        if (!emerging && t.quadrant != "niche") || t.documents < MIN_DOCS {
            continue;
        }
        let docs = docs_of(ctx, t, &index);
        let Some(lead) = first_topic(&t.words) else { continue };
        // The other side of the gap is a main topic the theme rarely meets. A theme that meets
        // them all is small, not cut off, and no gap.
        let mains: Vec<&str> = main_topics.iter().map(String::as_str).collect();
        let main_lead = meeting::apart(ctx, &[lead.as_str()], &mains).map(|(_, m)| m.to_string());
        if main_lead.is_none() && !mains.is_empty() {
            continue;
        }
        // Newest evidence comes from the theme's leading keyword, so it is on topic.
        let lead_docs = index.get(lead.as_str()).map(|&i| ctx.net.docs[i].clone()).unwrap_or_default();
        let mut evidence: Vec<EvidenceRef> = ctx.newest(&lead_docs, 2).into_iter().map(|id| EvidenceRef { paper_id: id, role: "mendukung", quote: None }).collect();
        for id in ctx.top(&docs, 3) {
            if !evidence.iter().any(|e| e.paper_id == id) {
                evidence.push(EvidenceRef { paper_id: id, role: "konteks", quote: None });
            }
        }
        let (kind, title, statement) = if emerging {
            (
                Kind::Emerging,
                tr!(
                    format!("Tema {lead} baru tumbuh dan belum terhubung dengan tema utama"),
                    format!("Theme {lead} is emerging and not yet linked to the main themes")
                ),
                tr!(
                    format!(
                        "Tema {} ({} dokumen) berada di kuadran baru muncul: {} dokumennya terbit {period}, di atas rata-rata koleksi ({}). Sentralitasnya rendah, artinya tema ini masih jarang dikaitkan dengan tema utama.",
                        t.name, t.documents, pct(t.recent_share), pct(map.collection_recent_share)
                    ),
                    format!(
                        "Theme {} ({} documents) sits in the emerging quadrant: {} of its documents were published in {period}, above the collection average ({}). Its centrality is low, so the theme is still rarely linked to the main themes.",
                        t.name, t.documents, pct(t.recent_share), pct(map.collection_recent_share)
                    )
                ),
            )
        } else {
            (
                Kind::Niche,
                tr!(
                    format!("Tema {lead} berkembang sendiri, terpisah dari tema utama"),
                    format!("Theme {lead} develops on its own, apart from the main themes")
                ),
                tr!(
                    format!(
                        "Tema {} ({} dokumen) adalah tema niche: rapat di dalam kelompoknya (densitas tinggi) tetapi jarang terhubung dengan tema lain (sentralitas rendah). Kaitannya dengan tema motor bisa menjadi celah riset.",
                        t.name, t.documents
                    ),
                    format!(
                        "Theme {} ({} documents) is a niche theme: dense within itself (high density) but rarely linked to other themes (low centrality). Its link to the motor themes may be a research gap.",
                        t.name, t.documents
                    )
                ),
            )
        };
        out.push(Draft {
            key: format!("{}:{}", if emerging { "emerging" } else { "niche" }, slug(&lead)),
            kind,
            terms: std::iter::once(lead.clone()).chain(main_lead.clone()).collect(),
            title,
            statement,
            parts: vec![
                part(tr!("Kebaruan", "Novelty"), 1.0 - t.x).because(tr!(
                    format!("lebih jarang terhubung dengan tema lain dibandingkan {:.0}% tema di peta", (1.0 - t.x) * 100.0),
                    format!("less linked to other themes than {:.0}% of the themes on the map", (1.0 - t.x) * 100.0)
                )),
                part(tr!("Bukti", "Evidence"), t.documents as f64 / 30.0).because(tr!(
                    format!("{} dokumen di tema ini (nilai penuh pada 30 dokumen)", t.documents),
                    format!("{} documents in the theme (full at 30)", t.documents)
                )),
                part("Momentum", ctx.momentum(&docs)).because(ctx.momentum_why(&docs)),
            ],
            signals: std::iter::once(Signal {
                analysis: tr!("Peta tematik", "Thematic map"),
                finding: tr!(
                    format!("Sentralitas {}, densitas {}, {} dokumen terbit {period}", decimal(t.centrality, 2), decimal(t.density, 2), pct(t.recent_share)),
                    format!("Centrality {:.2}, density {:.2}, {} of documents published in {period}", t.centrality, t.density, pct(t.recent_share))
                ),
                screen: "conceptual",
                tab: None,
            }).chain(main_lead.as_ref().and_then(|m| meeting::signal(ctx, &lead, m))).collect(),
            evidence,
        });
    }
    out
}
