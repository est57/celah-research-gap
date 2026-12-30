//! A methods paragraph on the use of AI, written from the stored counts (no AI involved),
//! so the thesis or paper states exactly what the AI did and how it was checked.

use crate::db::{ai_models::Models, ai_usage::AiUsage};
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

/// "a (OpenAI) dan b (Google)", saying so when some results carry no model name.
fn who(m: &Models) -> String {
    let mut all: Vec<String> = m.names.iter().map(|n| format!("{n} ({})", crate::ai::vendor_of(n))).collect();
    if m.unrecorded || all.is_empty() {
        all.push(tr!("model yang namanya tidak tercatat", "a model whose name was not recorded").into());
    }
    let last = all.pop().unwrap_or_default();
    if all.is_empty() { last } else { format!("{}{}{last}", all.join(", "), tr!(" dan ", " and ")) }
}

/// Sentences only for what was actually used; empty when no AI feature was used.
pub fn paragraph(u: &AiUsage, version: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    if u.suggestions > 0 {
        let who = who(&u.models.screening);
        out.push(tr!(
            format!("Penyaringan judul dan abstrak dibantu model bahasa {who} melalui aplikasi Celah {version}. Model memberikan saran masuk, keluar, atau ragu beserta alasannya untuk {} dokumen berdasarkan kriteria inklusi yang ditetapkan peneliti, sedangkan seluruh keputusan akhir ditetapkan oleh peneliti.", u.suggestions),
            format!("Title and abstract screening was assisted by the language model {who} through Celah {version}. The model suggested include, exclude or unsure, with a reason, for {} documents against the inclusion criteria set by the researcher, and the researcher made every final decision.", u.suggestions)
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
    let from_abstracts = u.matrix_ai_cells - u.matrix_pdf_cells;
    if from_abstracts > 0 {
        let who = who(&u.models.matrix);
        out.push(tr!(
            format!("Ekstraksi data awal untuk matriks literatur ({} sel) dihasilkan {who} dari abstrak, kemudian diperiksa dan diperbaiki oleh peneliti.", from_abstracts),
            format!("Initial data extraction for the literature matrix ({} cells) was produced by {who} from abstracts, then checked and corrected by the researcher.", from_abstracts)
        ));
    }
    if u.pdf_reads > 0 {
        let who = who(&u.models.pdf);
        out.push(tr!(
            format!("Teks lengkap {} artikel dibaca {who} untuk mengisi {} sel matriks literatur. Setiap isian disertai kutipan asli yang dicocokkan otomatis dengan teks PDF beserta halamannya, dan isian tanpa kutipan yang ditemukan tidak digunakan.", u.pdf_reads, u.matrix_pdf_cells),
            format!("The full text of {} articles was read by {who} to fill {} cells of the literature matrix. Every entry carries a verbatim quote matched automatically against the text of the PDF, with its page, and entries whose quote was not found were not used.", u.pdf_reads, u.matrix_pdf_cells)
        ));
    }
    if u.evidence_reads > 0 {
        let who = who(&u.models.evidence);
        out.push(tr!(
            format!("Untuk peta bukti, dokumen yang belum terbaca oleh aturan kata dikelompokkan oleh {who} dari judul dan abstraknya ({} pembacaan, dihitung per aspek). Setiap kategori disertai kutipan yang dicocokkan otomatis dengan teks asli; {} pembacaan tanpa kutipan yang cocok tidak digunakan.", u.evidence_reads, u.evidence_rejected),
            format!("For the evidence map, documents the word rules could not read were categorised by {who} from their titles and abstracts ({} readings, counted per aspect). Every category carries a quote matched automatically against the original text; {} readings without a matching quote were not used.", u.evidence_reads, u.evidence_rejected)
        ));
    }
    if u.vectors > 0 {
        let who = who(&u.models.vectors);
        out.push(tr!(
            format!("Pengelompokan topik semantik memakai vektor makna dari {who} untuk {} judul dan abstrak.", u.vectors),
            format!("Semantic topics were grouped with meaning vectors from {who} for {} titles and abstracts.", u.vectors)
        ));
    }
    let start = out.len();
    if u.deep_checks > 0 || u.conflicts > 0 {
        let who = who(&u.models.checks);
        out.push(tr!(
            format!("Pemeriksaan mendalam atas {} kandidat celah dan identifikasi {} pasangan temuan yang bertentangan dibantu {who}.", u.deep_checks, u.conflicts),
            format!("In-depth checks of {} gap candidates and the identification of {} pairs of conflicting findings were assisted by {who}.", u.deep_checks, u.conflicts)
        ));
    }
    if u.drafts > 0 {
        let who = who(&u.models.drafts);
        out.push(tr!(format!("Draf sintesis untuk {} topik disusun dengan bantuan {who}.", u.drafts), format!("Synthesis drafts for {} topics were written with the help of {who}.", u.drafts)));
    }
    if u.agent_steps > 0 {
        let who = who(&u.models.agent);
        out.push(tr!(format!("Asisten riset yang memakai {who} menjalankan {} langkah yang tercatat.", u.agent_steps), format!("A research assistant running on {who} carried out {} logged steps.", u.agent_steps)));
    }
    if out.len() > start {
        out.push(tr!(
            "Seluruh keluaran tersebut digunakan sebagai bahan awal; kutipan dan sitasi dibatasi pada sumber yang diberikan kepada model dan diperiksa ulang oleh peneliti.",
            "All of this output served as starting material; quotes and citations were limited to the sources given to the model and checked again by the researcher."
        ).into());
    }
    out.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{ai_usage, matrix_ai, open_memory};

    fn models(names: &[&str], unrecorded: bool) -> Models {
        Models { names: names.iter().map(|n| n.to_string()).collect(), unrecorded }
    }

    #[test]
    fn names_every_model_and_admits_the_unrecorded() {
        assert_eq!(who(&models(&["gpt-6.1-terra"], false)), "gpt-6.1-terra (OpenAI)");
        let mixed = who(&models(&["gpt-6.1-terra", "gemini-x"], true));
        assert!(mixed.starts_with("gpt-6.1-terra (OpenAI), gemini-x (Google)") && !mixed.contains("deepseek"));
        assert_eq!(who(&models(&[], true)), who(&models(&[], false)));
    }

    #[test]
    fn an_old_cell_is_not_credited_to_the_current_model() {
        let mut conn = open_memory();
        for id in [1, 2] {
            conn.execute("INSERT INTO papers (id, ext_id, title, abstract, origin) VALUES (?1, ?1, 'T', 'A', 'X')", [id]).unwrap();
        }
        assert_eq!(paragraph(&ai_usage::usage(&conn).unwrap(), "1"), "");
        conn.execute("INSERT INTO paper_matrix (paper_id, col, text, source) VALUES (1, 'aim', 'old', 'ai')", []).unwrap();
        let current = crate::ai::Provider::Openai.chat_model();
        assert!(!paragraph(&ai_usage::usage(&conn).unwrap(), "1").contains(current));
        matrix_ai::save(&mut conn, &[2], &[(2, ["x".into(), String::new(), String::new(), String::new(), String::new()])], current).unwrap();
        let u = ai_usage::usage(&conn).unwrap();
        assert!(paragraph(&u, "1").contains(current) && u.models_unrecorded);
    }
}
