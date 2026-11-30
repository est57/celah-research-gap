//! Possible collaborators for one gap: authors in the (filtered) collection who publish
//! on the gap's terms, ranked by matching documents, recent work and citations.

use super::journals::{matcher, GapTerms};
use crate::error::{AppError, AppResult};
use rusqlite::Connection;
use serde::Serialize;
use std::collections::HashMap;

const TOP: usize = 15;
/// The newest year of the collection and the two before it count as recent.
const RECENT_YEARS: i32 = 3;

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    pub key: String,
    pub label: String,
    pub matching: usize,
    pub recent: usize,
    pub citations: i64,
    pub last_year: Option<i32>,
    /// ISO code of the author's most frequent affiliation country, when known.
    pub country: Option<String>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Collaborators {
    pub title: String,
    pub terms: Vec<String>,
    /// Documents that match the gap.
    pub documents: usize,
    pub people: Vec<Person>,
}

/// People for the gap with `key`, as listed by Gap Explorer.
pub fn compute(conn: &Connection, key: &str) -> AppResult<Collaborators> {
    let list = super::gaps::compute(conn)?;
    let gap = list.gaps.iter().find(|g| g.key == key)
        .ok_or_else(|| AppError::Invalid(crate::tr!("celah tidak ditemukan dengan filter saat ini", "gap not found with the current filter").into()))?;
    let terms = GapTerms { title: gap.title.clone(), terms: gap.terms.clone() };
    let mut stmt = conn.prepare(
        "SELECT id, year, cited_by, lower(COALESCE(title, '') || ' | ' || COALESCE(abstract, '') || ' | ' || COALESCE(keywords, '') || ' | ' || COALESCE(keywords_plus, '')) FROM papers",
    )?;
    let rows: Vec<(i64, Option<i32>, i64, String)> = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?.collect::<Result<_, _>>()?;
    let texts: Vec<String> = rows.iter().map(|r| r.3.clone()).collect();
    let hits = matcher::matches(&texts, std::slice::from_ref(&terms));
    let matched: HashMap<i64, (Option<i32>, i64)> = rows.iter().zip(&hits).filter(|(_, h)| !h.is_empty()).map(|(r, _)| (r.0, (r.1, r.2))).collect();
    let recent_from = matched.values().filter_map(|m| m.0).max().map(|y| y - (RECENT_YEARS - 1));

    let mut authors = conn.prepare("SELECT paper_id, name_key, MIN(name) FROM paper_authors GROUP BY paper_id, name_key")?;
    let mut people: HashMap<String, Person> = HashMap::new();
    let mut papers_of: HashMap<String, Vec<i64>> = HashMap::new();
    for row in authors.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))? {
        let (paper, key, name) = row?;
        let Some(&(year, cited)) = matched.get(&paper) else { continue };
        let p = people.entry(key.clone()).or_insert_with(|| Person { key: key.clone(), label: name, matching: 0, recent: 0, citations: 0, last_year: None, country: None });
        p.matching += 1;
        p.recent += usize::from(matches!((year, recent_from), (Some(y), Some(from)) if y >= from));
        p.citations += cited;
        p.last_year = p.last_year.max(year);
        papers_of.entry(key).or_default().push(paper);
    }
    let mut out: Vec<Person> = people.into_values().collect();
    out.sort_by(|a, b| b.matching.cmp(&a.matching).then(b.recent.cmp(&a.recent)).then(b.citations.cmp(&a.citations)).then(a.label.cmp(&b.label)));
    out.truncate(TOP);
    let mut country = conn.prepare("SELECT code FROM paper_countries WHERE paper_id = ?1")?;
    for p in &mut out {
        let mut counts: HashMap<String, usize> = HashMap::new();
        for paper in papers_of.get(&p.key).into_iter().flatten() {
            for code in country.query_map([paper], |r| r.get::<_, String>(0))? {
                *counts.entry(code?).or_default() += 1;
            }
        }
        p.country = counts.into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0))).map(|(c, _)| c);
    }
    Ok(Collaborators { title: gap.title.clone(), terms: gap.terms.clone(), documents: matched.len(), people: out })
}

#[cfg(test)]
mod tests {
    use crate::db::{insert::insert_many, open_memory, papers::NewPaper};

    fn paper(id: usize, year: i32, kw: &str, author: &str, country: &str) -> NewPaper {
        NewPaper {
            ext_id: format!("p{id}"), title: format!("Paper {id}"), year: Some(year), cited_by: 5, keywords: Some(kw.into()),
            author_names: vec![author.into()], countries: vec![country.into()], ..Default::default()
        }
    }

    #[test]
    fn ranks_authors_who_publish_on_the_gap() {
        let mut items = Vec::new();
        for i in 0..30 {
            items.push(paper(i, 2016 + (i % 6) as i32, "deep learning; chest x-ray; cnn", "Lee, J", "KR"));
            items.push(paper(100 + i, 2017 + (i % 5) as i32, "cough sound; audio; triage", if i % 3 == 0 { "Rahman, M" } else { "Okafor, C" }, "BD"));
        }
        let mut conn = open_memory();
        insert_many(&mut conn, &items, "Test").unwrap();
        let gaps = crate::analysis::gaps::compute(&conn).unwrap();
        let gap = gaps.gaps.iter().find(|g| g.terms.iter().any(|t| t.contains("cough"))).expect("a cough gap");
        let c = super::compute(&conn, &gap.key).unwrap();
        assert!(c.documents > 0 && !c.people.is_empty());
        assert!(c.people.windows(2).all(|w| w[0].matching >= w[1].matching), "sorted by matching documents");
        assert!(c.people.iter().any(|p| p.country.as_deref() == Some("BD")));
        assert!(super::compute(&conn, "no-such-gap").is_err());
    }
}
