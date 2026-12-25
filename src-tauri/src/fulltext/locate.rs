//! Finds a quoted sentence in the text of a PDF. Only letters and digits are compared, so
//! line breaks, hyphenation and quotation marks do not matter; what comes back is always
//! the text of the PDF itself, never the wording that was searched for.

use super::{sentences, MAX_QUOTE};
use crate::text::clean;

/// Shorter quotes could be found anywhere.
const MIN_MATCH: usize = 25;

/// Lowercase letters and digits of `text`, and for each byte the place it came from.
fn letters(text: &str) -> (String, Vec<usize>) {
    let (mut out, mut from) = (String::with_capacity(text.len()), Vec::with_capacity(text.len()));
    for (i, c) in text.char_indices().filter(|(_, c)| c.is_alphanumeric()) {
        for low in c.to_lowercase() {
            out.push(low);
            from.resize(out.len(), i);
        }
    }
    (out, from)
}

/// Whether one of the two quotes contains the other.
pub fn overlaps(a: &str, b: &str) -> bool {
    let (a, b) = (letters(a).0, letters(b).0);
    a.contains(&b) || b.contains(&a)
}

/// Whether the text is cut inside a word or a number ("0.|91") at `at`.
fn inside(text: &str, at: usize) -> bool {
    let mut before = text[..at].chars().rev();
    let mut after = text[at..].chars();
    let (Some(l), Some(r)) = (before.next(), after.next()) else { return false };
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let point = |c: char| matches!(c, '.' | ',');
    (l.is_alphanumeric() && r.is_alphanumeric())
        || (digit(Some(l)) && point(r) && digit(after.next()))
        || (point(l) && digit(Some(r)) && digit(before.next()))
}

pub struct Index<'a> {
    pages: Vec<(&'a str, String, Vec<usize>)>,
}

impl<'a> Index<'a> {
    pub fn new(pages: &'a [String]) -> Self {
        Self { pages: pages.iter().map(|p| { let (low, from) = letters(p); (p.as_str(), low, from) }).collect() }
    }

    fn on_page(&self, page: usize, wanted: &str) -> Option<String> {
        let (text, low, from) = self.pages.get(page.checked_sub(1)?)?;
        let at = low.find(wanted)?;
        let (mut start, mut end) = (from[at], from[at + wanted.len() - 1]);
        end += text[end..].chars().next().map_or(0, char::len_utf8);
        while inside(text, start) {
            start -= text[..start].chars().next_back().map_or(0, char::len_utf8);
        }
        while inside(text, end) {
            end += text[end..].chars().next().map_or(0, char::len_utf8);
        }
        // Closing marks belong to the sentence.
        end += text[end..].chars().take_while(|c| matches!(c, '.' | '?' | '!' | ')' | '%' | '"' | '\u{201d}')).map(char::len_utf8).sum::<usize>();
        let found = sentences::unwrap(&text[start..end]);
        let short = clean(&found, MAX_QUOTE);
        Some(if found.chars().count() > MAX_QUOTE { format!("{short}...") } else { short })
    }

    /// The page and exact text of `quote`, looked for on the page named first.
    pub fn find(&self, quote: &str, page: usize) -> Option<(usize, String)> {
        // A stored quote that was shortened ends in dots; they are not letters.
        let wanted = letters(quote).0;
        if wanted.chars().count() < MIN_MATCH {
            return None;
        }
        std::iter::once(page).chain(1..=self.pages.len()).find_map(|p| Some((p, self.on_page(p, &wanted)?)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pages() -> Vec<String> {
        vec!["Intro text here.".into(), "Results\n\nThe model reached an AUC of 0.91 on radio-\ngraphs from \u{201c}primary care\u{201d} clinics. Next.".into()]
    }

    #[test]
    fn returns_the_text_of_the_pdf_and_its_real_page() {
        let doc = pages();
        let i = Index::new(&doc);
        let got = i.find("the model reached an AUC of 0.91 on radiographs from \"primary care\" clinics", 1).unwrap();
        assert_eq!(got, (2, "The model reached an AUC of 0.91 on radiographs from \u{201c}primary care\u{201d} clinics.".into()));
        assert_eq!(i.find(&got.1, 2), Some(got), "a stored quote is found again");
    }

    #[test]
    fn numbers_and_words_are_never_cut() {
        let doc = pages();
        let i = Index::new(&doc);
        assert!(i.find("Results. The model reached an AUC of 0", 2).unwrap().1.ends_with("0.91"));
        assert!(i.find("ults the model reached an auc of 0.91", 2).unwrap().1.starts_with("Results"));
    }

    #[test]
    fn refuses_changed_and_short_quotes() {
        let doc = pages();
        let i = Index::new(&doc);
        assert!(i.find("The model reached an AUC of 0.95 on radiographs", 2).is_none());
        assert!(i.find("primary care", 2).is_none());
        assert!(i.find("", 0).is_none());
    }

    #[test]
    fn overlap_ignores_punctuation() {
        assert!(overlaps("Future work should test field data.", "future work should test field data from clinics"));
        assert!(!overlaps("Future work", "Another sentence"));
    }
}
