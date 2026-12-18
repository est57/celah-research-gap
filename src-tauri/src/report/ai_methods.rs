//! A methods paragraph on the use of AI, written from the stored counts (no AI involved),
//! so the thesis or paper states exactly what the AI did and how it was checked.

use crate::db::ai_usage::AiUsage;
use crate::tr;

fn pct(a: i64, b: i64) -> String {
    if b == 0 { "0".into() } else { format!("{:.0}", a as f64 * 100.0 / b as f64) }
}

fn dec(v: f64) -> String {
    let s = format!("{v:.2}");
    if crate::lang::english() { s } else { s.replace('.', ",") }
}

fn strength(s: &str) -> &'static str {
    match s {
        "poor" => tr!("buruk", "poor"),
        "slight" => tr!("sangat lemah", "slight"),
        "fair" => tr!("cukup", "fair"),
        "moderate" => tr!("sedang", "moderate"),
        "substantial" => tr!("kuat", "substantial"),
        _ => tr!("hampir sempurna", "almost perfect"),
    }
}

/// Sentences only for what was actually used; empty when no AI feature was used.
pub fn paragraph(u: &AiUsage, version: &str) -> String {
    let [chat, embed, agent] = &u.models;
    let vendor = crate::ai::vendor_of(chat);
    let mut out: Vec<String> = Vec::new();
    if u.suggestions > 0 {
        out.push(tr!(
            format!("Penyaringan judul dan abstrak dibantu model bahasa {chat} ({vendor}) melalui aplikasi Celah {version}. Model memberikan saran masuk, keluar, atau ragu beserta alasannya untuk {} dokumen berdasarkan kriteria inklusi yang ditetapkan peneliti, sedangkan seluruh keputusan akhir ditetapkan oleh peneliti.", u.suggestions),
            format!("Title and abstract screening was assisted by the language model {chat} ({vendor}) through Celah {version}. The model suggested include, exclude or unsure, with a reason, for {} documents against the inclusion criteria set by the researcher, and the researcher made every final decision.", u.suggestions)
        ));
        if u.decided > 0 {
            out.push(tr!(
                format!("Dari {} saran yang telah diputuskan peneliti, {} ({}%) sesuai dengan keputusan akhir.", u.decided, u.followed, pct(u.followed, u.decided)),
                format!("Of {} suggestions the researcher has decided on, {} ({}%) matched the final decision.", u.decided, u.followed, pct(u.followed, u.decided))
            ));
        }
    }
    if let Some(a) = &u.agreement {
        out.push(tr!(
            format!("Untuk menilai keandalan, {} dokumen dipilih secara acak dan disaring ulang oleh peneliti tanpa melihat saran AI. Kesepakatan peneliti dan AI mencapai {}% dengan Cohen's kappa {} (kategori {} menurut Landis dan Koch).", a.n, pct((a.observed * 1000.0) as i64, 1000), dec(a.kappa), strength(a.strength)),
            format!("To assess reliability, {} randomly sampled documents were screened again by the researcher without seeing the AI suggestion. Agreement between the researcher and the AI was {}% with Cohen's kappa {} ({} by Landis and Koch).", a.n, pct((a.observed * 1000.0) as i64, 1000), dec(a.kappa), strength(a.strength))
        ));
    }
    if u.matrix_ai_cells > 0 {
        out.push(tr!(
            format!("Ekstraksi data awal untuk matriks literatur ({} sel) dihasilkan {chat} dari abstrak, kemudian diperiksa dan diperbaiki oleh peneliti.", u.matrix_ai_cells),
            format!("Initial data extraction for the literature matrix ({} cells) was produced by {chat} from abstracts, then checked and corrected by the researcher.", u.matrix_ai_cells)
        ));
    }
    if u.vectors > 0 {
        out.push(tr!(
            format!("Pengelompokan topik semantik memakai vektor makna {embed} untuk {} judul dan abstrak.", u.vectors),
            format!("Semantic topics were grouped with {embed} meaning vectors for {} titles and abstracts.", u.vectors)
        ));
    }
    if u.drafts > 0 || u.agent_runs > 0 {
        out.push(tr!(
            format!("Draf sintesis ({} topik) dan bantuan asisten riset ({agent}, {} langkah tercatat) digunakan sebagai bahan awal; setiap kutipan dan sitasi dibatasi pada dokumen di koleksi dan diperiksa ulang oleh peneliti.", u.drafts, u.agent_steps),
            format!("Synthesis drafts ({} topics) and the research assistant ({agent}, {} logged steps) served as starting material; every quote and citation was limited to documents in the collection and checked again by the researcher.", u.drafts, u.agent_steps)
        ));
    }
    out.join(" ")
}
