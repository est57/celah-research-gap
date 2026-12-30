//! Cells of the evidence map the researcher saved as gaps, with today's numbers.

use super::model::{part, Draft, EvidenceRef, Kind, Signal};
use crate::analysis::evidence_map::{saved, search, SavedCell, State};
use crate::error::AppResult;
use crate::lang::decimal;
use crate::tr;
use rusqlite::Connection;
use std::collections::HashMap;

/// Per gap key, the words that find its documents.
pub type Words = HashMap<String, Vec<String>>;

pub fn detect(conn: &Connection) -> AppResult<(Vec<Draft>, Words)> {
    let mut words = HashMap::new();
    let drafts = saved(conn)?.into_iter().map(|c| {
        words.insert(c.key.clone(), c.words.clone());
        draft(c)
    }).collect();
    Ok((drafts, words))
}

fn draft(c: SavedCell) -> Draft {
    let [a, b] = &c.names;
    let (n, expected) = (c.cell.observed, c.cell.expected);
    let about = decimal(expected, 1);
    let pct = (c.both as f64 / c.documents.max(1) as f64 * 100.0).round();
    let caution = match c.cell.state {
        State::Pending => tr!(
            format!(" Baru {pct}% dokumen terbaca pada kedua aspek, sehingga petunjuk ini belum cukup kuat."),
            format!(" Only {pct}% of the documents are read on both aspects, so this is not yet a firm indication.")
        ),
        State::Unsure => tr!(" Jumlah dokumennya belum cukup untuk memastikan bahwa hal ini bukan kebetulan.", " There are too few documents to rule out chance.").into(),
        State::Filled => tr!(" Dengan jumlah ini, gabungan tersebut tidak lagi tergolong jarang dalam koleksi.", " At this number the combination is no longer rare in the collection.").into(),
        State::Candidate | State::Irrelevant => String::new(),
    };
    // Only a cell the map itself calls a candidate earns its full novelty.
    let sure = if c.cell.state == State::Candidate { 1.0 } else { 0.5 };
    let novelty = if expected > 0.0 { (1.0 - n as f64 / expected).max(0.0) * sure } else { 0.0 };
    let rarer = c.only.iter().map(|o| o.len() + n).min().unwrap_or(0);

    let near = c.inside.iter().take(5).map(|&paper_id| EvidenceRef { paper_id, role: "hampir menjawab", quote: None });
    let context = c.only.iter().flat_map(|o| o.iter().take(2)).map(|&paper_id| EvidenceRef { paper_id, role: "konteks", quote: None });
    let evidence = near.chain(context).collect();
    let mut terms = c.names.to_vec();
    terms.extend(search::topic(&c.topic).unwrap_or_default().into_iter().take(1));
    Draft {
        title: tr!(format!("{a} dengan {b}: sel Peta bukti"), format!("{a} with {b}: evidence map cell")),
        statement: tr!(
            format!("Pada aspek {} dan {}, gabungan \"{a}\" dan \"{b}\" ditemukan dalam {n} dokumen, sedangkan perkiraannya sekitar {about} dokumen.{caution}", c.axes[0], c.axes[1]),
            format!("On the aspects {} and {}, \"{a}\" and \"{b}\" are combined in {n} documents, against about {about} expected.{caution}", c.axes[0], c.axes[1])
        ),
        terms,
        parts: vec![
            part(tr!("Kebaruan", "Novelty"), novelty).because(tr!(
                format!("{n} dokumen, sedangkan perkiraannya {about}{}", if sure < 1.0 { "; nilainya dibagi dua karena selnya bukan calon celah" } else { "" }),
                format!("{n} documents, {about} expected{}", if sure < 1.0 { "; halved because the cell is not a candidate" } else { "" })
            )),
            part(tr!("Bukti", "Evidence"), (rarer as f64 / 15.0).min(1.0)).because(tr!(
                format!("kategori yang lebih jarang memiliki {rarer} dokumen (nilai penuh pada 15)"),
                format!("the rarer category has {rarer} documents (full at 15)")
            )),
            part(tr!("Cakupan", "Coverage"), c.both as f64 / c.documents.max(1) as f64).because(tr!(
                format!("{} dari {} dokumen terbaca pada kedua aspek", c.both, c.documents),
                format!("{} of {} documents are read on both aspects", c.both, c.documents)
            )),
        ],
        signals: vec![Signal {
            analysis: tr!("Peta bukti", "Evidence map"),
            finding: tr!(format!("{n} dokumen pada sel ini (perkiraan {about})"), format!("{n} documents in this cell (expected {about})")),
            screen: "gaps",
            tab: Some("evidence"),
        }],
        evidence,
        key: c.key,
        kind: Kind::Evidence,
    }
}
