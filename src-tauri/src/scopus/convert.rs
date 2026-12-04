//! Scopus search entries mapped onto the app's paper record. Ids use the same
//! "scopus:<eid>" form as Scopus file imports, so both routes store a paper once.

use super::model::{Author, Entry};
use super::json::{many, text};
use crate::db::papers::{scopus_number, AuthorId, NewPaper};
use crate::geo::{self, affil};
use crate::import::limits::{MAX_ABSTRACT, MAX_FIELD, MAX_TITLE};
use crate::text::{authors_display, clean, clean_opt, join_list, normalize_doc_type, normalize_doi, normalize_issns, split_list};

pub(super) fn eid(raw: &str) -> Option<&str> {
    let ok = raw.starts_with("2-s2.0-") && raw.len() <= 40 && raw.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
    ok.then_some(raw)
}

fn author_name(a: &Author) -> Option<String> {
    let name = match (&a.surname, &a.given) {
        (Some(s), Some(g)) => format!("{s}, {g}"),
        _ => a.authname.clone()?,
    };
    Some(clean(&name, 120)).filter(|n| !n.is_empty())
}

fn author_id(a: &Author) -> AuthorId {
    let first_afid = many(&a.afid).into_iter().find_map(text);
    AuthorId { scopus: text(&a.authid).and_then(|i| scopus_number(&i)), afid: first_afid.and_then(|i| scopus_number(&i)) }
}

pub fn to_paper(e: Entry) -> Option<NewPaper> {
    if e.error.is_some() {
        return None;
    }
    let ext_id = format!("scopus:{}", eid(e.eid.as_deref()?)?);
    let title = clean_opt(e.title.as_deref(), MAX_TITLE)?;
    // The COMPLETE view lists every author with ids; STANDARD gives only the first name.
    let (mut names, ids): (Vec<String>, Vec<AuthorId>) = e.author.iter().filter_map(|a| Some((author_name(a)?, author_id(a)))).take(2_000).unzip();
    let author_ids = if ids.iter().any(|i| i.scopus.is_some()) { ids } else { Vec::new() };
    if names.is_empty() {
        names.extend(e.creator.as_deref().map(|c| clean(c, 120)).filter(|c| !c.is_empty()));
    }
    let (places, afids): (Vec<String>, Vec<Option<String>>) = e
        .affiliation
        .iter()
        .map(|a| {
            let place = [a.affilname.as_deref(), a.city.as_deref(), a.country.as_deref()].into_iter().flatten().collect::<Vec<_>>().join(", ");
            (place, text(&a.afid).and_then(|i| scopus_number(&i)))
        })
        .filter(|(s, _)| !s.is_empty())
        .take(200)
        .unzip();
    let countries = geo::countries_from(places.iter().map(String::as_str));
    let keywords = e.authkeywords.as_deref().and_then(|k| join_list(&split_list(k, '|', 100, 80), MAX_FIELD));
    Some(NewPaper {
        ext_id,
        doi: e.doi.as_deref().and_then(normalize_doi),
        title,
        year: e.cover_date.as_deref().and_then(|d| d.get(..4)?.parse().ok()).filter(|y| (1500..=2100).contains(y)),
        source_name: clean_opt(e.publication.as_deref(), MAX_FIELD),
        author_ids,
        issn: normalize_issns([e.issn.as_deref(), e.eissn.as_deref()].into_iter().flatten()),
        doc_type: e.subtype.as_deref().and_then(normalize_doc_type),
        cited_by: e.cited_by.as_deref().and_then(|c| c.trim().parse().ok()).unwrap_or(0i64).max(0),
        authors: authors_display(&names),
        author_count: names.len() as i64,
        author_names: names,
        has_affiliation: !places.is_empty(),
        affiliations: affil::collect(places.iter().zip(afids).map(|(p, afid)| affil::from_text(p, true).map(|a| affil::Affiliation { scopus_afid: afid, ..a }))),
        corresponding_country: countries.first().cloned(),
        countries,
        abstract_text: clean_opt(e.description.as_deref(), MAX_ABSTRACT),
        keywords,
        keywords_plus: None,
        ref_count: 0,
        refs: Vec::new(),
        cites: Vec::new(),
    })
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
