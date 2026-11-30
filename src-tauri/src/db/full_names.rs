//! Replaces initials ("Liu, X.") with full author names ("Liu, Xiaoming") when a later
//! import or an OpenAlex lookup brings them, matching authors by position and surname.

use super::insert::name_key;
use crate::error::AppResult;
use crate::text::authors_display;
use rusqlite::{params, Connection, OptionalExtension};

/// True when the given names are only initials: "Liu, X.", "Do, D.-T.", "Gmitter F.G.".
pub fn is_initials(name: &str) -> bool {
    let given = match name.split_once(',') {
        Some((_, g)) => g.to_string(),
        None => name.split_whitespace().skip(1).collect::<Vec<_>>().join(" "),
    };
    let parts: Vec<&str> = given.split(|c: char| c.is_whitespace() || c == '.' || c == '-').filter(|p| !p.is_empty()).collect();
    !parts.is_empty() && parts.iter().all(|p| p.chars().count() == 1 || (p.chars().count() <= 3 && p.chars().all(char::is_uppercase)))
}

fn surname(name: &str) -> String {
    let s = name.split_once(',').map_or_else(|| name.split_whitespace().next().unwrap_or(""), |(s, _)| s);
    name_key(s)
}

/// `full` in "Surname, Given" form when it names the same person as `stored`; OpenAlex
/// writes "Given Surname", which is turned around. None when the surnames differ.
pub fn upgraded(stored: &str, full: &str) -> Option<String> {
    let want = surname(stored);
    if want.is_empty() {
        return None;
    }
    let turned = if full.contains(',') {
        (surname(full) == want).then(|| full.trim().to_string())?
    } else {
        let words: Vec<&str> = full.split_whitespace().collect();
        // The surname may be several words ("van der Berg"); find where it starts.
        let start = (1..words.len()).find(|&i| name_key(&words[i..].join(" ")) == want)?;
        format!("{}, {}", words[start..].join(" "), words[..start].join(" "))
    };
    // Only a name with more than initials is an upgrade.
    (!is_initials(&turned)).then_some(turned)
}

/// Upgrades the stored authors of `paper` with `names` (same order). Returns how many changed.
pub fn upgrade(conn: &Connection, paper: i64, names: &[String]) -> AppResult<usize> {
    let mut stmt = conn.prepare_cached("SELECT position, name FROM paper_authors WHERE paper_id = ?1 ORDER BY position")?;
    let stored: Vec<(i64, String)> = stmt.query_map(params![paper], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
    if stored.is_empty() || stored.len() != names.len() {
        return Ok(0);
    }
    let mut alias = conn.prepare_cached("SELECT to_key FROM author_aliases WHERE from_key = ?1")?;
    let mut update = conn.prepare_cached("UPDATE paper_authors SET name = ?3, name_key = ?4 WHERE paper_id = ?1 AND position = ?2")?;
    let mut changed = 0;
    for ((pos, old), new) in stored.iter().zip(names) {
        let Some(full) = is_initials(old).then(|| upgraded(old, new)).flatten() else { continue };
        // Names the researcher merged earlier keep pointing at the merged author.
        let raw = name_key(&full);
        let key: String = alias.query_row(params![raw], |r| r.get(0)).optional()?.unwrap_or(raw);
        changed += update.execute(params![paper, pos, full, key])?;
    }
    if changed > 0 {
        let mut all = conn.prepare_cached("SELECT name FROM paper_authors WHERE paper_id = ?1 ORDER BY position")?;
        let list: Vec<String> = all.query_map(params![paper], |r| r.get(0))?.collect::<Result<_, _>>()?;
        conn.execute("UPDATE papers SET authors = ?2 WHERE id = ?1", params![paper, authors_display(&list)])?;
    }
    Ok(changed)
}

/// (id, DOI) of documents with a DOI, an author given only as initials, and no lookup yet,
/// newest first, at most `limit`. With `limit` 0 it only counts them.
pub fn pending(conn: &Connection, limit: usize) -> AppResult<(Vec<(i64, String)>, usize)> {
    let mut stmt = conn.prepare(
        "SELECT p.id, p.doi, group_concat(a.name, char(31)) FROM papers p JOIN paper_authors a ON a.paper_id = p.id
         WHERE p.doi IS NOT NULL AND p.doi <> '' AND p.id NOT IN (SELECT paper_id FROM author_names_checked)
         GROUP BY p.id ORDER BY p.year DESC, p.id DESC",
    )?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))?;
    let (mut out, mut count) = (Vec::new(), 0);
    for row in rows {
        let (id, doi, names) = row?;
        if names.split('\u{1f}').any(is_initials) {
            count += 1;
            if out.len() < limit {
                out.push((id, doi));
            }
        }
    }
    Ok((out, count))
}

pub fn mark_checked(conn: &Connection, id: i64) -> AppResult<()> {
    conn.execute("INSERT OR IGNORE INTO author_names_checked (paper_id) VALUES (?1)", params![id])?;
    Ok(())
}

#[cfg(test)]
#[path = "full_names_tests.rs"]
mod tests;
