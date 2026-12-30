//! Finds a category's terms in a title and abstract: whole words, case and punctuation
//! ignored; a term ending in * also matches longer words.

/// Lowercase words separated by single spaces, with a space at both ends.
pub fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push(' ');
    for c in text.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with(' ') {
            out.push(' ');
        }
    }
    if !out.ends_with(' ') {
        out.push(' ');
    }
    out
}

/// A term ready to be searched for in normalized text.
pub struct Needle {
    pub term: String,
    text: String,
}

impl Needle {
    pub fn new(term: &str) -> Self {
        let mut text = normalize(term);
        if term.trim_end().ends_with('*') {
            text.pop();
        }
        Self { term: term.trim_end_matches('*').to_string(), text }
    }

    pub fn is_in(&self, normalized: &str) -> bool {
        normalized.contains(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_whole_words_and_prefixes() {
        let text = normalize("A Cross-Sectional survey; wawancara mendalam (n=12)");
        let has = |t: &str| Needle::new(t).is_in(&text);
        assert!(has("cross sectional") && has("cross-sectional") && has("wawancara") && has("interview") == has("interviews"));
        assert!(!has("sectional surveys") && !has("section") && has("section*"));
        assert!(has("a") && has("12"), "the first and last word match too");
    }
}
