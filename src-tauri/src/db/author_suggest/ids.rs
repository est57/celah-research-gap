//! Scopus author and affiliation ids as evidence for name suggestions. Names that carry
//! the same Scopus author id are one Scopus profile, whatever their spelling; names whose
//! ids never meet are separate profiles, which Scopus sometimes splits for one person.

use super::shared;
use crate::error::AppResult;
use rusqlite::Connection;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// Per name key: (Scopus author ids, Scopus affiliation ids).
pub type Ids = HashMap<String, (HashSet<String>, HashSet<String>)>;

pub fn load(conn: &Connection) -> AppResult<Ids> {
    let mut stmt = conn.prepare("SELECT name_key, scopus_id, scopus_afid FROM paper_authors WHERE scopus_id IS NOT NULL OR scopus_afid IS NOT NULL")?;
    let mut rows = stmt.query([])?;
    let mut out: Ids = HashMap::new();
    while let Some(r) = rows.next()? {
        let (key, id, afid): (String, Option<String>, Option<String>) = (r.get(0)?, r.get(1)?, r.get(2)?);
        let e = out.entry(key).or_default();
        e.0.extend(id);
        e.1.extend(afid);
    }
    Ok(out)
}

/// Name keys that share a Scopus author id, at most `max` per group, each key in one group.
/// Only keys with a single author id count: a key with several ("wang y") is a short name
/// written for several people, and one of their ids says nothing about the others.
pub fn groups(ids: &Ids, max: usize) -> Vec<Vec<String>> {
    let mut by_id: BTreeMap<&String, BTreeSet<&String>> = BTreeMap::new();
    for (key, (authors, _)) in ids.iter().filter(|(_, (a, _))| a.len() == 1) {
        for id in authors {
            by_id.entry(id).or_default().insert(key);
        }
    }
    let (mut used, mut out) = (HashSet::new(), Vec::new());
    for keys in by_id.into_values() {
        let free: Vec<String> = keys.into_iter().filter(|k| !used.contains(*k)).take(max).cloned().collect();
        if free.len() >= 2 {
            used.extend(free.iter().cloned());
            out.push(free);
        }
    }
    out
}

pub struct Evidence {
    /// Every variant carries one and the same Scopus author id, and no other.
    pub same_id: bool,
    /// Every variant has an id and no two share one.
    pub different_ids: bool,
    /// Affiliation ids that at least two variants have in common.
    pub shared_affiliations: usize,
}

pub fn evidence(keys: &[&String], ids: &Ids) -> Evidence {
    let empty = (HashSet::new(), HashSet::new());
    let sets: Vec<&(HashSet<String>, HashSet<String>)> = keys.iter().map(|k| ids.get(*k).unwrap_or(&empty)).collect();
    let all_have = !sets.is_empty() && sets.iter().all(|s| !s.0.is_empty());
    let single = sets.first().filter(|f| f.0.len() == 1 && sets.iter().all(|s| s.0 == f.0));
    Evidence {
        same_id: all_have && single.is_some(),
        different_ids: all_have && shared(&sets.iter().map(|s| &s.0).collect::<Vec<_>>()) == 0,
        shared_affiliations: shared(&sets.iter().map(|s| &s.1).collect::<Vec<_>>()),
    }
}
