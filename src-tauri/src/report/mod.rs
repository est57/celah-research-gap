//! Draft research-gap section and bibliography from the accepted gaps.

pub mod bibtex;
pub mod cite;
mod citations;
pub mod ai_methods;
pub mod chapter;
pub mod docx;
mod docx_parts;
mod framing_text;
mod markdown;
mod more_refs;
pub(crate) mod names;
pub mod summary;
mod text;

use crate::analysis::gaps::{self, model::Gap};
use crate::error::{AppError, AppResult};
use citations::{evidence_ids, Citations};
use cite::Style;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use text::Lang;

const MAIN_CITES: usize = 3;
const NEAR_CITES: usize = 2;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReportParams {
    /// "apa" or "ieee".
    pub style: String,
    /// "id" or "en".
    pub language: String,
    pub include_verification: bool,
    /// References cited per gap: 5 (core evidence), 8 or 12 (more from the collection).
    #[serde(default = "core_refs")]
    pub refs_per_gap: u32,
}

fn core_refs() -> u32 {
    more_refs::CHOICES[0]
}

#[derive(Serialize)]
pub struct ReportParagraph {
    pub key: String,
    pub heading: String,
    pub text: String,
    /// Research problem, objectives and questions of a gap; absent in the methods draft.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub framing: Option<crate::analysis::gaps::framing::Framing>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub title: String,
    pub intro: String,
    pub paragraphs: Vec<ReportParagraph>,
    pub references_title: String,
    pub references: Vec<String>,
    pub bibtex: String,
    pub ris: String,
    pub markdown: String,
    /// Titles of cited documents that were retracted, so the window can warn.
    pub retracted: Vec<String>,
}

pub fn build(conn: &Connection, p: &ReportParams) -> AppResult<Report> {
    let style = match p.style.as_str() {
        "apa" => Style::Apa,
        "ieee" => Style::Ieee,
        _ => return Err(AppError::Invalid(crate::tr!("gaya sitasi tidak dikenal", "unknown citation style").into())),
    };
    let lang = match p.language.as_str() {
        "id" => Lang::Id,
        "en" => Lang::En,
        _ => return Err(AppError::Invalid(crate::tr!("bahasa tidak dikenal", "unknown language").into())),
    };
    let per_gap = more_refs::check(p.refs_per_gap)?;
    let list = gaps::compute(conn)?;
    let accepted: Vec<&Gap> = list.gaps.iter().filter(|g| g.status == "accepted").collect();
    if accepted.is_empty() {
        return Err(AppError::Invalid(
            crate::tr!(
                "belum ada celah yang diterima; tandai celah sebagai Diterima di Gap Explorer",
                "no accepted gap yet; mark gaps as Accepted in Gap Explorer"
            )
            .into(),
        ));
    }
    let core: Vec<Vec<i64>> = accepted.iter().map(|g| [evidence_ids(g, false, MAIN_CITES), evidence_ids(g, true, NEAR_CITES)].concat()).collect();
    let extra = more_refs::extras(conn, &accepted, &core, per_gap.saturating_sub(MAIN_CITES + NEAR_CITES))?;
    let mut ids: Vec<i64> = accepted.iter().flat_map(|g| g.evidence.iter().map(|e| e.paper_id)).collect();
    ids.extend(extra.iter().flatten());
    let works = cite::load(conn, &ids)?;
    let mut cites = Citations { style, works: &works, order: Vec::new() };

    let paragraphs: Vec<ReportParagraph> = accepted
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let main = cites.group(&evidence_ids(g, false, MAIN_CITES));
            let near = cites.group(&evidence_ids(g, true, NEAR_CITES));
            let mut parts = vec![text::claim(lang, g.kind, &g.terms, &main, i)];
            // One quote with its page, from a document this paragraph already cites.
            if let Some((id, quote, page)) = g.evidence.iter().filter(|e| core[i].contains(&e.paper_id)).find_map(|e| Some((e.paper_id, e.quote.as_deref()?, e.page?))) {
                parts.push(text::quoted(lang, &cites.narrative(id), quote, page));
            }
            parts.extend(text::closest(lang, &near));
            let more: Vec<i64> = extra[i].iter().copied().filter(|id| works.contains_key(id)).collect();
            if !more.is_empty() {
                parts.push(text::others(lang, &cites.group(&more)));
            }
            if p.include_verification {
                parts.extend(g.check.as_ref().map(|c| text::verification(lang, c)));
            }
            parts.push(text::question(lang, g.kind, &g.terms));
            let heading = match lang {
                Lang::Id => g.title.clone(),
                Lang::En => text::heading_en(&g.terms),
            };
            ReportParagraph { key: g.key.clone(), heading, text: parts.join(" "), framing: Some(g.framing.clone()) }
        })
        .collect();

    let (references, owned) = citations::references(&cites);
    let (title, references_title) = match lang {
        Lang::Id => ("Celah penelitian", "Daftar pustaka"),
        Lang::En => ("Research gaps", "References"),
    };
    let intro = text::intro(lang, list.documents, list.field, accepted.len());
    let markdown = markdown::render(title, &intro, &paragraphs, references_title, &references, style);
    Ok(Report {
        title: title.into(),
        intro,
        paragraphs,
        references_title: references_title.into(),
        references,
        bibtex: bibtex::bibtex(&owned),
        ris: bibtex::ris(&owned),
        markdown,
        retracted: crate::db::retractions::retracted_titles(conn, &cites.order)?,
    })
}

#[cfg(test)]
mod tests;
