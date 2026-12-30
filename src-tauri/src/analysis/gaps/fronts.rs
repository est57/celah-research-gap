//! Isolated research fronts: coupling clusters that are cited well above their
//! publication years' average but share few references with the other fronts.

use super::model::{part, slug, Draft, EvidenceRef, Kind, Signal};
use super::{meeting, Ctx};
use crate::lang::decimal;
use crate::tr;
use crate::analysis::coupling_map::{self, CouplingCluster, CouplingMapParams};
use crate::error::AppResult;
use rusqlite::{params, Connection, OptionalExtension};

const DOCUMENTS: u32 = 200;
const MIN_SIZE: usize = 3;
const MIN_IMPACT: f64 = 1.0;

fn years(conn: &Connection, ids: &[i64]) -> AppResult<Vec<i32>> {
    let mut stmt = conn.prepare("SELECT year FROM papers WHERE id = ?1")?;
    let mut out = Vec::new();
    for id in ids {
        if let Some(Some(y)) = stmt.query_row(params![id], |r| r.get::<_, Option<i32>>(0)).optional()? {
            out.push(y);
        }
    }
    Ok(out)
}

pub fn detect(conn: &Connection, ctx: &Ctx) -> AppResult<Vec<Draft>> {
    let map = coupling_map::compute(conn, &CouplingMapParams { documents: DOCUMENTS })?;
    // The front every other cluster is compared with: the most central one.
    let Some(main) = map.clusters.iter().filter(|c| !c.keywords.is_empty()).max_by(|a, b| a.centrality.total_cmp(&b.centrality)) else {
        return Ok(Vec::new());
    };
    if map.clusters.len() < 3 {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for c in map.clusters.iter().filter(|c| c.quadrant == "niche" && c.size >= MIN_SIZE && c.impact >= MIN_IMPACT && c.id != main.id) {
        // Fronts that cite different works may still share topics; those are no gap.
        let (own, other): (Vec<&str>, Vec<&str>) = (c.keywords.iter().map(String::as_str).collect(), main.keywords.iter().map(String::as_str).collect());
        let Some((a, b)) = meeting::apart(ctx, &own, &other) else { continue };
        let ys = years(conn, &c.members)?;
        let mut d = draft(c, main, a, b, ctx.momentum_of_years(&ys), ctx.momentum_why_of(&ys));
        d.signals.extend(meeting::signal(ctx, a, b));
        out.push(d);
    }
    Ok(out)
}

fn draft(c: &CouplingCluster, main: &CouplingCluster, a: &str, b: &str, momentum: f64, momentum_why: String) -> Draft {
    let mut evidence: Vec<EvidenceRef> = c.documents.iter().take(3).map(|d| EvidenceRef { paper_id: d.id, role: "mendukung", quote: None }).collect();
    evidence.extend(main.documents.iter().take(2).map(|d| EvidenceRef { paper_id: d.id, role: "konteks", quote: None }));
    Draft {
        key: format!("front:{}:{}", slug(a), slug(b)),
        kind: Kind::Front,
        title: tr!(
            format!("Front riset {a} berdampak tinggi tetapi terpisah dari front utama"),
            format!("High-impact research front on {a} is separate from the main front")
        ),
        statement: tr!(
            format!(
                "{} dokumen tentang ({}) saling merujuk karya yang sama dan disitasi {} kali rata-rata tahun terbitnya, tetapi jarang berbagi rujukan dengan front utama ({}). Pendekatan dari front ini belum banyak dibawa ke arus utama.",
                c.size, c.keywords.join(", "), decimal(c.impact, 1), main.keywords.join(", ")
            ),
            format!(
                "{} documents on ({}) cite the same works and are cited {:.1} times the average for their publication years, yet rarely share references with the main front ({}). Approaches from this front have not yet reached the mainstream.",
                c.size, c.keywords.join(", "), c.impact, main.keywords.join(", ")
            )
        ),
        terms: vec![a.to_string(), b.to_string()],
        parts: vec![
            part(tr!("Kebaruan", "Novelty"), 1.0 - c.x).because(tr!(
                format!("lebih sedikit berbagi rujukan dengan front lain dibandingkan {:.0}% klaster", (1.0 - c.x) * 100.0),
                format!("shares fewer references with other fronts than {:.0}% of the clusters", (1.0 - c.x) * 100.0)
            )),
            part(tr!("Bukti", "Evidence"), c.size as f64 / 10.0).because(tr!(
                format!("{} dokumen di klaster, dampak sitasi {}", c.size, decimal(c.impact, 2)),
                format!("{} documents in the cluster, citation impact {:.2}", c.size, c.impact)
            )),
            part("Momentum", momentum).because(momentum_why),
        ],
        signals: vec![Signal {
            analysis: tr!("Peta kopling", "Coupling map"),
            finding: tr!(
                format!("kuadran niche berdampak, dampak {}, sentralitas {}", decimal(c.impact, 2), decimal(c.centrality, 1)),
                format!("high-impact niche quadrant, impact {:.2}, centrality {:.1}", c.impact, c.centrality)
            ),
            screen: "intellectual",
            tab: Some("coupling"),
        }],
        evidence,
    }
}
