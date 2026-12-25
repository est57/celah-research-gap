//! The two files the researchers exchange, as JSON. A file comes from someone else's
//! computer, so everything read from it is checked and cleaned before use.

use super::MAX_DOCS;
use crate::db::papers::NewPaper;
use crate::db::screening::{MAX_NOTE, REASONS};
use crate::error::{AppError, AppResult};
use crate::import::limits::MAX_FILE_BYTES;
use crate::text::{clean, clean_opt, normalize_doi};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

const FORMAT: &str = "celah-screening";
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
pub struct Head {
    pub format: String,
    pub version: u32,
    pub token: String,
}

impl Head {
    pub fn new(token: &str) -> Self {
        Self { format: FORMAT.into(), version: VERSION, token: token.into() }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Doc {
    #[serde(rename = "ref")]
    pub reference: i64,
    pub ext_id: String,
    pub doi: Option<String>,
    pub title: String,
    pub year: Option<i32>,
    pub authors: String,
    pub source: Option<String>,
    pub doc_type: Option<String>,
    pub abstract_text: Option<String>,
    pub keywords: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Decision {
    #[serde(rename = "ref")]
    pub reference: i64,
    pub decision: String,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Body {
    Task { criteria: String, documents: Vec<Doc> },
    Result { decisions: Vec<Decision> },
}

#[derive(Serialize, Deserialize)]
pub struct File {
    #[serde(flatten)]
    pub head: Head,
    #[serde(flatten)]
    pub body: Body,
}

fn broken() -> AppError {
    AppError::Invalid(crate::tr!("berkas ini bukan berkas skrining Celah, atau isinya rusak", "this is not a Celah screening file, or it is damaged").into())
}

/// A source id is later used to ask that source for more data, so only plain ones are kept.
fn plain_id(raw: &str, reference: i64) -> String {
    let ok = !raw.is_empty() && raw.len() <= 330 && raw.chars().all(|c| c.is_ascii_graphic());
    let strict = raw.strip_prefix("scopus:").or_else(|| raw.strip_prefix("openalex:"));
    let safe = strict.is_none_or(|id| id.chars().all(|c| c.is_ascii_alphanumeric() || "-._".contains(c)));
    if ok && safe { raw.into() } else { format!("celah-ref:{reference}") }
}

impl Doc {
    pub fn paper(&self) -> NewPaper {
        let authors = clean(&self.authors, 500);
        NewPaper {
            ext_id: plain_id(&self.ext_id, self.reference),
            doi: self.doi.as_deref().and_then(normalize_doi),
            title: clean(&self.title, 1000),
            year: self.year.filter(|y| (1500..=2100).contains(y)),
            source_name: clean_opt(self.source.as_deref(), 500),
            doc_type: clean_opt(self.doc_type.as_deref(), 60),
            abstract_text: clean_opt(self.abstract_text.as_deref(), 20_000),
            keywords: clean_opt(self.keywords.as_deref(), 4000),
            authors,
            ..Default::default()
        }
    }
}

impl Decision {
    fn check(&mut self) -> bool {
        match self.decision.as_str() {
            "include" => (self.reason, self.note) = Default::default(),
            "exclude" => {
                self.note = clean(&self.note, MAX_NOTE);
                if !REASONS.contains(&self.reason.as_str()) {
                    self.reason = "other".into();
                }
            }
            _ => return false,
        }
        true
    }
}

pub fn parse(text: &str) -> AppResult<File> {
    let head: Head = serde_json::from_str(text).map_err(|_| broken())?;
    if head.format != FORMAT || head.token.len() != 32 || !head.token.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(broken());
    }
    if head.version > VERSION {
        return Err(AppError::Invalid(crate::tr!("berkas ini dibuat dengan versi Celah yang lebih baru; perbarui Celah terlebih dahulu", "this file was made with a newer version of Celah; update Celah first").into()));
    }
    let mut file: File = serde_json::from_str(text).map_err(|_| broken())?;
    let mut seen = HashSet::new();
    let sound = match &mut file.body {
        Body::Task { documents, .. } => {
            (1..=MAX_DOCS).contains(&documents.len()) && documents.iter().all(|d| d.reference > 0 && seen.insert(d.reference) && !clean(&d.title, 1000).is_empty())
        }
        Body::Result { decisions } => (1..=MAX_DOCS).contains(&decisions.len()) && decisions.iter_mut().all(|d| seen.insert(d.reference) && d.check()),
    };
    if sound { Ok(file) } else { Err(broken()) }
}

pub fn write(token: &str, body: Body) -> AppResult<Vec<u8>> {
    let bytes = serde_json::to_vec(&File { head: Head::new(token), body }).map_err(|_| AppError::Internal)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(AppError::Invalid(crate::tr!("berkas ini melebihi 50 MB dan tidak akan dapat dibuka rekan Anda; pilih bagian dokumen yang lebih kecil", "this file is over 50 MB, so your colleague could not open it; choose a smaller share of documents").into()));
    }
    Ok(bytes)
}
