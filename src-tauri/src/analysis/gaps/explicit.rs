//! Explicit gaps: sentences in abstracts and attached PDFs where authors name what is still unknown.

use super::model::{part, slug, Draft, EvidenceRef, Kind, Quote, Signal};
use super::Ctx;
use crate::tr;
use crate::db::pdf_quotes::StoredQuote;
use crate::error::AppResult;
use crate::fulltext::{has_cue, GAP_CUES};
use rusqlite::Connection;
use std::collections::{BTreeMap, HashMap};

const MAX_QUOTE: usize = 400;
const MIN_SENTENCES: usize = 2;
const MAX_RESULTS: usize = 6;

fn gap_sentences(text: &str) -> Vec<String> {
    text.split_inclusive(['.', '?', '!'])
        .map(str::trim)
        .filter(|s| has_cue(s, &GAP_CUES))
        .map(|s| s.chars().take(MAX_QUOTE).collect())
        .collect()
}

/// The open question a document names: from its PDF when one is attached, else its abstract.
fn open_question(pdf: Option<&Vec<StoredQuote>>, abstract_text: Option<&str>) -> Option<Quote> {
    let from_pdf = pdf.and_then(|list| list.iter().find(|q| q.kind == "gap")).map(|q| Quote { text: q.text.clone(), page: Some(q.page) });
    from_pdf.or_else(|| gap_sentences(abstract_text?).into_iter().next().map(|text| Quote { text, page: None }))
}

pub fn detect(conn: &Connection, ctx: &Ctx, pdf: &HashMap<i64, Vec<StoredQuote>>) -> AppResult<Vec<Draft>> {
    let net = &ctx.net;
    let doc_of: HashMap<i64, usize> = net.paper_ids.iter().enumerate().map(|(d, &id)| (id, d)).collect();
    let mut words_of: Vec<Vec<usize>> = vec![Vec::new(); net.years.len()];
    for (w, docs) in net.docs.iter().enumerate() {
        for &d in docs {
            words_of[d].push(w);
        }
    }
    // Group each quote under the document's most specific keyword (rarest, but used at least 3 times).
    let mut groups: BTreeMap<usize, Vec<(usize, Quote)>> = BTreeMap::new();
    let mut stmt = conn.prepare("SELECT id, abstract FROM papers")?;
    let mut rows = stmt.query([])?;
    while let Some(r) = rows.next()? {
        let (id, text): (i64, Option<String>) = (r.get(0)?, r.get(1)?);
        let Some(&d) = doc_of.get(&id) else { continue };
        let Some(&w) = words_of[d].iter().filter(|&&w| net.freq[w] >= 3).max_by_key(|&&w| (std::cmp::Reverse(net.freq[w]), w)) else {
            continue;
        };
        if let Some(sentence) = open_question(pdf.get(&id), text.as_deref()) {
            groups.entry(w).or_default().push((d, sentence));
        }
    }

    let max_freq = net.freq.first().copied().unwrap_or(1).max(1) as f64;
    let mut out: Vec<Draft> = groups
        .into_iter()
        .filter(|(_, quotes)| quotes.len() >= MIN_SENTENCES)
        .map(|(w, mut quotes)| {
            // Quotes with a page number are the easiest to check, so they are shown first.
            quotes.sort_by_key(|(_, q)| q.page.is_none());
            let kw = &net.labels[w];
            let docs: Vec<usize> = quotes.iter().map(|(d, _)| *d).collect();
            Draft {
                key: format!("explicit:{}", slug(kw)),
                kind: Kind::Explicit,
                terms: vec![kw.clone()],
                title: tr!(format!("Penulis menyebut {kw} masih perlu diteliti lebih lanjut"), format!("Authors say {kw} needs further study")),
                statement: tr!(
                    format!(
                        "{} dokumen tentang \"{kw}\" menyatakan sendiri di abstrak atau isi artikelnya bahwa ada hal yang belum terjawab atau perlu riset lanjutan.",
                        quotes.len()
                    ),
                    format!("{} documents on \"{kw}\" state in their abstract or full text that open questions remain or further research is needed.", quotes.len())
                ),
                parts: vec![
                    part(tr!("Kebaruan", "Novelty"), 1.0 - net.freq[w] as f64 / max_freq).because(tr!(
                        format!("\"{kw}\" muncul di {} dokumen, sedangkan istilah teratas di {max_freq:.0} dokumen", net.freq[w]),
                        format!("\"{kw}\" is in {} documents, the top term in {max_freq:.0}", net.freq[w])
                    )),
                    part(tr!("Bukti", "Evidence"), quotes.len() as f64 / 5.0).because(tr!(
                        format!("{} kalimat celah di abstrak atau PDF (nilai penuh pada 5)", quotes.len()),
                        format!("{} gap sentences in abstracts or PDFs (full at 5)", quotes.len())
                    )),
                    part("Momentum", ctx.momentum(&docs)).because(ctx.momentum_why(&docs)),
                ],
                signals: vec![Signal {
                    analysis: tr!("Kalimat celah di abstrak dan PDF", "Gap sentences in abstracts and PDFs"),
                    finding: tr!(
                        format!("{} kalimat seperti \"future research\" atau \"remains unclear\"", quotes.len()),
                        format!("{} sentences such as \"future research\" or \"remains unclear\"", quotes.len())
                    ),
                    screen: "collection",
                    tab: None,
                }],
                evidence: quotes
                    .iter()
                    .take(4)
                    .map(|(d, q)| EvidenceRef { paper_id: net.paper_ids[*d], role: "mendukung", quote: Some(q.clone()) })
                    .collect(),
            }
        })
        .collect();
    out.sort_by_key(|d| std::cmp::Reverse(d.evidence.len()));
    out.truncate(MAX_RESULTS);
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_cue_sentences() {
        let s = super::gap_sentences("CNNs work well. Robustness to phone microphones remains unclear. Future research should test field data!");
        assert_eq!(s.len(), 2);
        assert!(s[0].starts_with("Robustness"));
    }
}
