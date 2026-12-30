//! Countries named in a title or abstract, in English or Indonesian. Names count only when
//! capitalized, so "Aspergillus niger" is no country, and the longest name wins, so
//! "Papua New Guinea" is not Guinea.

use crate::geo::names::NAMES;
use std::collections::HashMap;
use std::sync::LazyLock;

/// Indonesian names, and names that only look like a country (empty code).
const MORE: &[(&str, &str)] = &[
    ("afrika selatan", "ZA"), ("aljazair", "DZ"), ("amerika serikat", "US"), ("arab saudi", "SA"), ("belanda", "NL"), ("belgia", "BE"),
    ("brazil", "BR"), ("cina", "CN"), ("tiongkok", "CN"), ("filipina", "PH"), ("inggris", "GB"), ("irlandia", "IE"), ("italia", "IT"),
    ("jepang", "JP"), ("jerman", "DE"), ("kamboja", "KH"), ("kanada", "CA"), ("korea selatan", "KR"), ("korea utara", "KP"), ("maroko", "MA"),
    ("meksiko", "MX"), ("mesir", "EG"), ("norwegia", "NO"), ("polandia", "PL"), ("prancis", "FR"), ("perancis", "FR"), ("rusia", "RU"),
    ("selandia baru", "NZ"), ("singapura", "SG"), ("spanyol", "ES"), ("suriah", "SY"), ("swedia", "SE"), ("swiss", "CH"), ("turki", "TR"),
    ("yordania", "JO"), ("yunani", "GR"), ("u.s.", "US"), ("u.k.", "GB"),
    ("new south wales", "AU"), ("new mexico", "US"), ("guinea pig", ""), ("guinea pigs", ""), ("guinea fowl", ""),
];

type Names = HashMap<String, Vec<(Vec<String>, &'static str)>>;

/// Names by their first word, longest first.
static BY_WORD: LazyLock<Names> = LazyLock::new(|| {
    let mut map: Names = HashMap::new();
    for (name, code) in NAMES.iter().chain(MORE) {
        let words: Vec<String> = words(name).map(str::to_string).collect();
        map.entry(words[0].clone()).or_default().push((words, code));
    }
    map.values_mut().for_each(|v| v.sort_by_key(|(w, _)| std::cmp::Reverse(w.len())));
    map
});

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty())
}

/// Codes of the countries named, in reading order.
pub fn named_in(text: &str) -> Vec<&'static str> {
    let raw: Vec<&str> = words(text).collect();
    let low: Vec<String> = raw.iter().map(|w| w.to_lowercase()).collect();
    let mut out: Vec<&'static str> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        let hit = raw[i].starts_with(char::is_uppercase)
            .then(|| BY_WORD.get(&low[i])?.iter().find(|(w, _)| low[i..].starts_with(w)))
            .flatten();
        // "US" is a country only in running text: in a title set in capitals it may be the pronoun.
        let us = raw[i] == "US" && i > 0 && raw[i - 1].chars().any(char::is_lowercase);
        let (code, step) = hit.map_or(if us { ("US", 1) } else { ("", 1) }, |(w, code)| (*code, w.len()));
        if !code.is_empty() && !out.contains(&code) {
            out.push(code);
        }
        i += step;
    }
    out
}

/// The code of a country given by its full name, in either language.
pub fn code_of(name: &str) -> Option<&'static str> {
    let wanted: Vec<String> = words(name).map(str::to_lowercase).collect();
    BY_WORD.get(wanted.first()?)?.iter().find(|(w, code)| *w == wanted && !code.is_empty()).map(|(_, code)| *code)
}

/// Every name of a country, in both languages. Two letters are left out: "us" is mostly a pronoun.
pub fn names_of(code: &str) -> Vec<String> {
    NAMES.iter().chain(MORE).filter(|(name, c)| *c == code && name.len() > 2 && !name.contains('.')).map(|(name, _)| (*name).to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_names_in_context() {
        assert_eq!(named_in("Tuberculosis in South Africa, India and the US"), ["ZA", "IN", "US"]);
        assert_eq!(named_in("Studi di Jepang dan Korea Selatan"), ["JP", "KR"]);
        assert_eq!(named_in("Papua New Guinea and South Sudan"), ["PG", "SS"]);
        assert!(named_in("Aspergillus niger in Guinea pigs; TELL US MORE").is_empty());
        assert_eq!((code_of("Arab Saudi"), code_of("kenya"), code_of("South")), (Some("SA"), Some("KE"), None));
    }
}
