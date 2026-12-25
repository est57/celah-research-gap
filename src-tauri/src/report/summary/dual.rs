//! The sentence of the methods draft on screening by two researchers.

use super::text::dec;
use crate::analysis::kappa::Agreement;
use crate::dual::{self, state};
use crate::error::AppResult;
use crate::report::text::Lang;
use rusqlite::Connection;

pub struct Dual {
    agreement: Agreement,
    sampled: bool,
    differing: i64,
    settled: i64,
}

pub fn gather(conn: &Connection) -> AppResult<Option<Dual>> {
    let (Some(set), Some(agreement)) = (dual::set(conn)?, state::agreement(conn)?) else { return Ok(None) };
    let (differing, settled) = state::differences(conn)?;
    Ok(Some(Dual { agreement, sampled: set.share < 100, differing, settled }))
}

fn strength(lang: Lang, s: &'static str) -> &'static str {
    if lang == Lang::En {
        return s;
    }
    match s {
        "poor" => "buruk",
        "slight" => "sangat lemah",
        "fair" => "cukup",
        "moderate" => "sedang",
        "substantial" => "kuat",
        _ => "hampir sempurna",
    }
}

/// Starts with a space, to follow the methods paragraph.
pub fn sentence(lang: Lang, d: &Dual) -> String {
    let a = &d.agreement;
    let (p, k, s) = (dec(lang, a.observed * 100.0, 1), dec(lang, a.kappa, 2), strength(lang, a.strength));
    let mut out = match lang {
        Lang::Id => format!(
            " Judul dan abstrak {} dokumen{} disaring secara terpisah oleh dua peneliti, dengan kesepakatan {p}% dan Cohen's kappa {k} (kategori {s} menurut Landis dan Koch).",
            a.n, if d.sampled { " yang dipilih secara acak" } else { "" }
        ),
        Lang::En => format!(
            " Titles and abstracts of {} {}documents were screened independently by two researchers, with {p}% agreement and a Cohen's kappa of {k} ({s} by Landis and Koch).",
            a.n, if d.sampled { "randomly selected " } else { "" }
        ),
    };
    // Said only once every difference has been settled.
    if d.differing > 0 && d.settled == d.differing {
        out.push_str(&match lang {
            Lang::Id => format!(" Perbedaan keputusan pada {} dokumen ditinjau kembali satu per satu untuk menetapkan keputusan akhir.", d.differing),
            Lang::En => format!(" Differing decisions on {} {} were reviewed one by one to reach a final decision.", d.differing, if d.differing == 1 { "document" } else { "documents" }),
        });
    }
    out
}
