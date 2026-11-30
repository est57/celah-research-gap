//! Extra references per gap when the researcher asks for more than the core evidence:
//! first the gap's remaining evidence, then the most cited collection documents that
//! contain the gap's terms.

use crate::analysis::gaps::model::Gap;
use crate::analysis::journals::{matcher, GapTerms};
use crate::error::{AppError, AppResult};
use rusqlite::Connection;

/// References per gap the report may cite; 5 is the core evidence alone.
pub const CHOICES: [u32; 3] = [5, 8, 12];

pub fn check(n: u32) -> AppResult<usize> {
    if CHOICES.contains(&n) {
        Ok(n as usize)
    } else {
        Err(AppError::Invalid(crate::tr!("jumlah rujukan per celah harus 5, 8, atau 12", "references per gap must be 5, 8 or 12").into()))
    }
}

/// For each gap, up to `extra` more document ids that are not in `used[i]`.
pub fn extras(conn: &Connection, gaps: &[&Gap], used: &[Vec<i64>], extra: usize) -> AppResult<Vec<Vec<i64>>> {
    if extra == 0 {
        return Ok(vec![Vec::new(); gaps.len()]);
    }
    let mut stmt = conn.prepare(
        "SELECT id, cited_by, lower(COALESCE(title, '') || ' | ' || COALESCE(abstract, '') || ' | ' || COALESCE(keywords, '') || ' | ' || COALESCE(keywords_plus, '')) FROM papers",
    )?;
    let docs: Vec<(i64, i64, String)> = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<Result<_, _>>()?;
    let texts: Vec<String> = docs.iter().map(|d| d.2.clone()).collect();
    let terms: Vec<GapTerms> = gaps.iter().map(|g| GapTerms { title: g.title.clone(), terms: g.terms.clone() }).collect();
    let hits = matcher::matches(&texts, &terms);
    Ok(gaps
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let mut out: Vec<i64> = g.evidence.iter().map(|e| e.paper_id).filter(|id| !used[i].contains(id)).collect();
            let mut matching: Vec<&(i64, i64, String)> = docs.iter().zip(&hits).filter(|(_, h)| h.contains(&i)).map(|(d, _)| d).collect();
            matching.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            for d in matching {
                if !out.contains(&d.0) && !used[i].contains(&d.0) {
                    out.push(d.0);
                }
            }
            out.truncate(extra);
            out
        })
        .collect())
}
