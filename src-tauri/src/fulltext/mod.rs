//! Sentences on limitations and open questions in the text of an article's PDF, each with
//! its page. The window reads the PDF; this module only sees plain text per page.

pub mod ai;
pub mod locate;
pub mod matching;
mod sentences;

use crate::error::{AppError, AppResult};
use crate::text::clean;
use crate::tr;

pub const MAX_PAGES: usize = 600;
const MAX_CHARS: usize = 5_000_000;
const MAX_QUOTES: usize = 30;
const MAX_QUOTE: usize = 600;
const MIN_QUOTE: usize = 40;
/// Below this many letters the PDF holds images, not text.
const MIN_LETTERS: usize = 500;

/// Phrases with which authors name an open question.
pub const GAP_CUES: [&str; 32] = [
    "future research", "future work", "future studies", "future study", "further research", "further studies", "further study is", "further work",
    "further investigation", "remains unclear", "remain unclear", "remains unknown", "remain unknown", "little is known",
    "not been explored", "not yet been", "limited evidence", "knowledge gap", "research gap", "warrant further", "should be explored", "needs to be validated",
    "penelitian selanjutnya", "penelitian lanjutan", "penelitian lebih lanjut", "studi lanjutan", "peneliti selanjutnya",
    "belum banyak diteliti", "belum diteliti", "masih jarang diteliti", "perlu diteliti", "perlu dikaji lebih",
];
/// A limitation counts when the authors speak of their own study.
const LIMITATION_WORDS: [&str; 2] = ["limitation", "keterbatasan"];
const OWN_STUDY: [&str; 15] = [
    " our ", " we ", " this study", " this work", " this paper", " this research", " this review", " this analysis", " this comparison", "present study",
    "penelitian ini", "studi ini", "kajian ini", " kami ", " peneliti ",
];
const REFERENCE_HEADINGS: [&str; 7] = ["references", "reference", "bibliography", "literature cited", "daftar pustaka", "daftar rujukan", "referensi"];

#[derive(Clone, Debug, PartialEq)]
pub struct Quote {
    /// Page in the PDF file, from 1.
    pub page: usize,
    /// "gap" or "limitation".
    pub kind: &'static str,
    pub text: String,
}

pub fn has_cue(sentence: &str, cues: &[&str]) -> bool {
    let low = sentence.to_lowercase();
    cues.iter().any(|c| low.contains(c))
}

fn is_reference_heading(block: &str) -> bool {
    let line = block.lines().next().unwrap_or_default();
    let words = line.trim_matches(|c: char| !c.is_alphabetic()).to_lowercase();
    REFERENCE_HEADINGS.contains(&words.as_str())
}

fn kind_of(sentence: &str) -> Option<&'static str> {
    if has_cue(sentence, &GAP_CUES) {
        Some("gap")
    } else {
        (has_cue(sentence, &LIMITATION_WORDS) && has_cue(&format!(" {sentence}"), &OWN_STUDY)).then_some("limitation")
    }
}

/// Checks the pages sent by the window: number, size, and that there is text at all.
pub fn check(pages: &[String]) -> AppResult<()> {
    if pages.is_empty() || pages.len() > MAX_PAGES || pages.iter().map(String::len).sum::<usize>() > MAX_CHARS {
        return Err(AppError::Invalid(tr!(format!("PDF maksimal {MAX_PAGES} halaman"), format!("a PDF has at most {MAX_PAGES} pages"))));
    }
    if pages.iter().flat_map(|p| p.chars()).filter(|c| c.is_alphabetic()).take(MIN_LETTERS).count() < MIN_LETTERS {
        return Err(AppError::Invalid(tr!(
            "PDF ini tidak memuat teks yang dapat dibaca; kemungkinan hasil pindaian",
            "this PDF has no readable text; it is probably a scan"
        ).into()));
    }
    Ok(())
}

/// Quotes in page order, up to the reference list. A sentence announcing limitations is
/// kept with the one after it, which usually names the first.
pub fn quotes(pages: &[String]) -> Vec<Quote> {
    let mut out: Vec<Quote> = Vec::new();
    for (i, page) in pages.iter().enumerate() {
        for block in page.split("\n\n") {
            // A contents page may list "References" early on.
            if i * 3 >= pages.len() && is_reference_heading(block) {
                return out;
            }
            let list = sentences::of_block(block);
            let mut n = 0;
            while n < list.len() {
                let mut text = list[n].clone();
                n += 1;
                let Some(kind) = kind_of(&text) else { continue };
                if kind == "limitation" && list.get(n).is_some_and(|next| kind_of(next).is_none() && text.len() + next.len() < MAX_QUOTE) {
                    text = format!("{text} {}", list[n]);
                    n += 1;
                }
                let long = text.chars().count() > MAX_QUOTE;
                let mut text = clean(&text, MAX_QUOTE);
                if long {
                    text.push_str("...");
                }
                if text.chars().count() >= MIN_QUOTE && !out.iter().any(|q| q.text == text) {
                    out.push(Quote { page: i + 1, kind, text });
                }
                if out.len() == MAX_QUOTES {
                    return out;
                }
            }
        }
    }
    out
}

/// Lowercase words of more than three letters.
fn words(s: &str) -> Vec<String> {
    s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() > 3).map(str::to_string).collect()
}

/// Whether most words of `title` are on the first two pages, to notice a wrong file.
pub fn title_found(title: &str, pages: &[String]) -> bool {
    let wanted = words(title);
    // Line ends may hyphenate a word, so the text is also searched without them.
    let text = pages.iter().take(2).map(|p| p.to_lowercase().replace("-\n", "")).collect::<Vec<_>>().join("\n");
    let have: std::collections::HashSet<String> = words(&text).into_iter().collect();
    wanted.is_empty() || wanted.iter().filter(|w| have.contains(*w)).count() * 10 >= wanted.len() * 7
}

#[cfg(test)]
mod tests;
