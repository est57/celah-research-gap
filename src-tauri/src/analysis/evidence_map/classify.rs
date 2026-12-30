//! Places every document of the filtered collection on the given axes: the researcher's
//! entry first, then the categories AI found, then what the title and abstract say, then (country
//! only) the authors' country.

use super::place::named_in;
use super::text::{normalize, Needle};
use crate::db::facets::{self, AiAnswer, Axis, Outcome};
use crate::error::AppResult;
use rusqlite::Connection;
use std::collections::HashMap;

/// A document's place on one axis.
#[derive(Default, Clone, Debug)]
pub struct Place {
    /// (category id, the term it was found by).
    pub values: Vec<(i64, Option<String>)>,
    /// Something is known, even when it is none of the listed categories (another country).
    pub known: bool,
    /// "user", "ai", "text", "author" or "" when nothing is known.
    pub origin: &'static str,
    /// The sentences an AI answer rests on.
    pub quotes: Vec<String>,
}

impl Place {
    /// Known, or checked by the researcher or AI and found not stated.
    pub fn read(&self) -> bool {
        self.known || matches!(self.origin, "user" | "ai")
    }

    pub fn has(&self, id: Option<i64>) -> bool {
        self.values.iter().any(|v| Some(v.0) == id)
    }
}

pub struct Placed {
    pub paper: i64,
    /// In the order the axes were given.
    pub axes: Vec<Place>,
}

/// Reads documents on one axis.
pub struct Reader {
    axis: Axis,
    entries: HashMap<i64, Vec<i64>>,
    ai: HashMap<i64, AiAnswer>,
    needles: Vec<(i64, Vec<Needle>)>,
}

impl Reader {
    /// Reads from the text and the authors' countries only when `entries` is empty.
    pub fn new(axis: &Axis, entries: HashMap<i64, Vec<i64>>) -> Self {
        let needles = axis.values.iter().filter_map(|v| Some((v.id?, v.terms.iter().map(|t| Needle::new(t)).collect()))).collect();
        Self { axis: axis.clone(), entries, ai: HashMap::new(), needles }
    }

    pub fn with_ai(mut self, ai: HashMap<i64, AiAnswer>) -> Self {
        self.ai = ai;
        self
    }

    pub fn place(&self, paper: i64, raw: &str, normalized: &str, authors: Option<&Vec<String>>) -> Place {
        if let Some(ids) = self.entries.get(&paper) {
            return Place { values: ids.iter().map(|&id| (id, None)).collect(), known: !ids.is_empty(), origin: "user", quotes: Vec::new() };
        }
        let ai = self.ai.get(&paper);
        if let Some(a) = ai.filter(|a| a.outcome == Outcome::Listed && !a.values.is_empty()) {
            let (values, quotes) = a.values.iter().map(|(id, quote)| ((*id, None), quote.clone())).unzip();
            return Place { values, known: true, origin: "ai", quotes };
        }
        let place = self.drafted(raw, normalized, authors);
        match ai.map(|a| (a.outcome, &a.quote)) {
            Some((Outcome::Other, quote)) if !place.known => Place { known: true, origin: "ai", quotes: vec![quote.clone()], ..Default::default() },
            Some((Outcome::None, _)) if !place.known => Place { origin: "ai", ..Default::default() },
            _ => place,
        }
    }

    /// What the text says by the rules, and the authors' country behind it.
    fn drafted(&self, raw: &str, normalized: &str, authors: Option<&Vec<String>>) -> Place {
        if self.axis.kind == "country" {
            let named: Vec<String> = named_in(raw).into_iter().map(Into::into).collect();
            let (codes, origin) = if named.is_empty() { (authors.cloned().unwrap_or_default(), "author") } else { (named, "text") };
            let values = self.axis.values.iter().filter(|v| v.code.as_ref().is_some_and(|c| codes.contains(c))).filter_map(|v| Some((v.id?, None))).collect();
            return Place { values, known: !codes.is_empty(), origin: if codes.is_empty() { "" } else { origin }, quotes: Vec::new() };
        }
        let values: Vec<_> = self.needles.iter().filter_map(|(id, list)| list.iter().find(|n| n.is_in(normalized)).map(|n| (*id, Some(n.term.clone())))).collect();
        Place { known: !values.is_empty(), origin: if values.is_empty() { "" } else { "text" }, values, quotes: Vec::new() }
    }
}

pub fn classify(conn: &Connection, axes: &[&Axis]) -> AppResult<Vec<Placed>> {
    let readers = axes.iter().map(|&axis| Ok(Reader::new(axis, facets::entries(conn, axis.id)?).with_ai(facets::ai_answers(conn, axis.id)?))).collect::<AppResult<Vec<_>>>()?;
    let mut countries: HashMap<i64, Vec<String>> = HashMap::new();
    if axes.iter().any(|a| a.kind == "country") {
        for row in conn.prepare("SELECT paper_id, code FROM paper_countries")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))? {
            let (paper, code): (i64, String) = row?;
            countries.entry(paper).or_default().push(code);
        }
    }
    let mut stmt = conn.prepare("SELECT id, title, COALESCE(abstract, '') FROM papers ORDER BY id")?;
    let mut rows = stmt.query([])?;
    let mut out = Vec::new();
    while let Some(r) = rows.next()? {
        let paper: i64 = r.get(0)?;
        let raw = format!("{}. {}", r.get::<_, String>(1)?, r.get::<_, String>(2)?);
        let normalized = normalize(&raw);
        out.push(Placed { paper, axes: readers.iter().map(|x| x.place(paper, &raw, &normalized, countries.get(&paper))).collect() });
    }
    Ok(out)
}

/// The two different axes with these ids.
fn pair(conn: &Connection, row: i64, col: i64) -> AppResult<(Axis, Axis)> {
    let list = facets::axes(conn)?;
    let find = |id: i64| list.iter().find(|a| a.id == id).cloned();
    match (find(row), find(col)) {
        (Some(r), Some(c)) if row != col => Ok((r, c)),
        _ => facets::invalid(crate::tr!("pilih dua aspek yang berbeda", "choose two different aspects")),
    }
}

/// Both axes and the documents placed on them. `within` is a category of a third axis; it
/// keeps only the documents in that category.
pub fn read(conn: &Connection, row: i64, col: i64, within: Option<i64>) -> AppResult<(Axis, Axis, Vec<Placed>)> {
    let (r, c) = pair(conn, row, col)?;
    let Some(id) = within else {
        let placed = classify(conn, &[&r, &c])?;
        return Ok((r, c, placed));
    };
    let third = facets::axes(conn)?.into_iter().find(|a| a.id != row && a.id != col && a.values.iter().any(|v| v.id == Some(id)));
    let Some(third) = third else {
        return facets::invalid(crate::tr!("kategori pembatas harus berasal dari aspek lain", "the limiting category must come from another aspect"));
    };
    let mut placed = classify(conn, &[&r, &c, &third])?;
    placed.retain(|p| p.axes[2].has(Some(id)));
    placed.iter_mut().for_each(|p| p.axes.truncate(2));
    Ok((r, c, placed))
}
