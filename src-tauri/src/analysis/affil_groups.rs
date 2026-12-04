//! Institution name keys joined by Scopus affiliation id. Two keys that carry the same id
//! anywhere in the collection are one institution, and so is every key linked to them
//! through another shared id. The group is named by the key used most often. A key seen in
//! more than one country, or with many ids, is a generic name ("ministry health") shared by
//! different institutions, so it never links anything.

use crate::error::AppResult;
use rusqlite::Connection;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Ids one key may carry and still link: Scopus sometimes keeps two or three profiles for
/// one institution.
const MAX_IDS_PER_KEY: usize = 3;

fn root(parent: &mut HashMap<String, String>, key: &str) -> String {
    let mut k = key.to_string();
    while let Some(p) = parent.get(&k).filter(|p| **p != k) {
        k = p.clone();
    }
    parent.insert(key.to_string(), k.clone());
    k
}

/// Name key -> group key, for keys that share an id with another key. Read from the whole
/// collection (main schema), so a filter never hides the evidence for a merge.
pub fn load(conn: &Connection) -> AppResult<HashMap<String, String>> {
    let mut stmt = conn.prepare(
        "SELECT name_key, scopus_afid, country, COUNT(*) FROM main.paper_affiliations WHERE scopus_afid IS NOT NULL GROUP BY name_key, scopus_afid, country",
    )?;
    let rows: Vec<(String, String, Option<String>, i64)> = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?.collect::<Result<_, _>>()?;
    let mut seen: HashMap<&str, (HashSet<&str>, HashSet<&str>)> = HashMap::new();
    for (key, afid, country, _) in &rows {
        let e = seen.entry(key).or_default();
        e.0.insert(afid);
        e.1.extend(country.as_deref());
    }
    let linkable = |key: &str| seen.get(key).is_some_and(|(ids, countries)| ids.len() <= MAX_IDS_PER_KEY && countries.len() <= 1);
    let mut uses: HashMap<String, i64> = HashMap::new();
    let mut first_of: HashMap<&str, &str> = HashMap::new();
    let mut parent: HashMap<String, String> = HashMap::new();
    for (key, afid, _, n) in rows.iter().filter(|r| linkable(&r.0)) {
        *uses.entry(key.clone()).or_default() += n;
        match first_of.get(afid.as_str()) {
            None => {
                first_of.insert(afid, key);
            }
            Some(first) => {
                let (a, b) = (root(&mut parent, first), root(&mut parent, key));
                if a != b {
                    parent.insert(b, a);
                }
            }
        }
    }
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for key in uses.keys() {
        let r = root(&mut parent, key);
        groups.entry(r).or_default().push(key.clone());
    }
    let mut out = HashMap::new();
    for keys in groups.into_values().filter(|g| g.len() > 1) {
        let name = keys.iter().max_by(|a, b| uses[*a].cmp(&uses[*b]).then(b.cmp(a))).cloned().unwrap_or_default();
        out.extend(keys.into_iter().map(|k| (k, name.clone())));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use crate::db::open_memory;

    #[test]
    fn joins_keys_through_shared_ids_and_names_them_by_use() {
        let conn = open_memory();
        conn.execute_batch(
            "INSERT INTO papers (id, ext_id, title, title_key, origin) VALUES (1, 'a', 'a', 'a', 'T'), (2, 'b', 'b', 'b', 'T'), (3, 'c', 'c', 'c', 'T'), (4, 'd', 'd', 'd', 'T');
             INSERT INTO paper_affiliations (paper_id, name_key, name, scopus_afid) VALUES
               (1, 'university dhaka', 'University of Dhaka', '60000001'),
               (2, 'university dhaka', 'University of Dhaka', '60000001'),
               (3, 'dhaka university', 'Dhaka University', '60000001'),
               (3, 'dhaka medical college', 'Dhaka Medical College', '60000009'),
               (4, 'dhaka university', 'Dhaka University', '60000002'),
               (4, 'du dhaka', 'DU, Dhaka', '60000002'),
               (4, 'university dhaka', 'University of Dhaka', '60000001'),
               (4, 'stanford university', 'Stanford University', NULL);
             INSERT INTO paper_affiliations (paper_id, name_key, name, country, scopus_afid) VALUES
               (1, 'ministry health', 'Ministry of Health', 'ID', '60000101'),
               (2, 'ministry health', 'Ministry of Health', 'MY', '60000102'),
               (2, 'kementerian kesehatan', 'Kementerian Kesehatan', 'ID', '60000101'),
               (3, 'ministry health malaysia', 'Ministry of Health Malaysia', 'MY', '60000102');",
        )
        .unwrap();
        let g = super::load(&conn).unwrap();
        assert_eq!(g.get("du dhaka").map(String::as_str), Some("university dhaka"), "linked through Dhaka University's two ids");
        assert_eq!(g.get("dhaka university").map(String::as_str), Some("university dhaka"));
        assert!(!g.contains_key("dhaka medical college") && !g.contains_key("stanford university"), "alone in their groups");
        assert!(!g.contains_key("kementerian kesehatan") && !g.contains_key("ministry health malaysia"), "a name used in two countries links nothing");
    }
}
