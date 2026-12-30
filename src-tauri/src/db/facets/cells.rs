//! The researcher's verdict on a cell: saved as a gap for Gap Explorer, or not relevant.
//! A cell without a verdict is not stored, and nothing is marked automatically.

use super::{axes, invalid};
use crate::analysis::gaps::model::slug;
use crate::error::AppResult;
use rusqlite::{params, Connection};

/// Saved gaps are recomputed with every gap list, so their number is bounded.
const MAX_SAVED: i64 = 40;
/// Characters of a category name in the key, which must fit the 300 bytes of a review key.
const IN_KEY: usize = 30;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    Gap,
    Irrelevant,
}

pub struct Cell {
    /// Category ids, the smaller first.
    pub a: i64,
    pub b: i64,
    pub mark: Mark,
    /// Gap Explorer's key; empty when not relevant.
    pub key: String,
    /// Topic of literature checks, as the researcher left it.
    pub topic: String,
}

pub fn cells(conn: &Connection) -> AppResult<Vec<Cell>> {
    let mut stmt = conn.prepare("SELECT value_a, value_b, mark, gap_key, topic FROM facet_cells ORDER BY created_at, value_a, value_b")?;
    let rows = stmt.query_map([], |r| {
        let mark = if r.get::<_, String>(2)? == "gap" { Mark::Gap } else { Mark::Irrelevant };
        Ok(Cell { a: r.get(0)?, b: r.get(1)?, mark, key: r.get(3)?, topic: r.get(4)? })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// The two categories in stored order with their names; they must be of different axes.
fn pair(conn: &Connection, x: i64, y: i64) -> AppResult<[(i64, String); 2]> {
    let list = axes(conn)?;
    let find = |id: i64| list.iter().find_map(|a| a.values.iter().find(|v| v.id == Some(id)).map(|v| (a.id, v.name.clone())));
    match (find(x.min(y)), find(x.max(y))) {
        (Some((ax, na)), Some((bx, nb))) if ax != bx => Ok([(x.min(y), na), (x.max(y), nb)]),
        _ => invalid(crate::tr!("sel tidak ditemukan; muat ulang halaman ini", "cell not found; reload this page")),
    }
}

/// Saves the cell as a gap and returns its key. The key keeps the names of the first save, so
/// a renamed category does not lose its review.
pub fn save_gap(conn: &Connection, x: i64, y: i64, topic: &str) -> AppResult<String> {
    let [(a, na), (b, nb)] = pair(conn, x, y)?;
    let saved = cells(conn)?;
    if let Some(cell) = saved.iter().find(|c| (c.a, c.b, c.mark) == (a, b, Mark::Gap)) {
        set_topic(conn, a, b, topic)?;
        return Ok(cell.key.clone());
    }
    if saved.iter().filter(|c| c.mark == Mark::Gap).count() as i64 >= MAX_SAVED {
        return invalid(crate::tr!(format!("paling banyak {MAX_SAVED} celah dari Peta bukti dapat disimpan"), format!("at most {MAX_SAVED} gaps from the evidence map can be saved")));
    }
    let short = |name: &str| slug(name).chars().take(IN_KEY).collect::<String>();
    let key = format!("evidence:{}:{}:{a}-{b}", short(&na), short(&nb));
    put(conn, a, b, "gap", &key, topic)?;
    Ok(key)
}

/// Rules the cell out; a gap saved from it leaves Gap Explorer, its review stays in the history.
pub fn mark_irrelevant(conn: &Connection, x: i64, y: i64) -> AppResult<()> {
    let [(a, _), (b, _)] = pair(conn, x, y)?;
    put(conn, a, b, "irrelevant", "", "")
}

fn put(conn: &Connection, a: i64, b: i64, mark: &str, key: &str, topic: &str) -> AppResult<()> {
    conn.execute("INSERT OR REPLACE INTO facet_cells (value_a, value_b, mark, gap_key, topic) VALUES (?1, ?2, ?3, ?4, ?5)", params![a, b, mark, key, topic])?;
    Ok(())
}

/// Removes the verdict, whichever it is.
pub fn clear_cell(conn: &Connection, x: i64, y: i64) -> AppResult<()> {
    if conn.execute("DELETE FROM facet_cells WHERE value_a = ?1 AND value_b = ?2", params![x.min(y), x.max(y)])? == 0 {
        return invalid(crate::tr!("sel ini tidak memiliki tanda", "this cell has no mark"));
    }
    Ok(())
}

/// Keeps the topic used for the latest check of a saved gap, so verification repeats it.
pub fn set_topic(conn: &Connection, x: i64, y: i64, topic: &str) -> AppResult<()> {
    conn.execute("UPDATE facet_cells SET topic = ?3 WHERE value_a = ?1 AND value_b = ?2 AND mark = 'gap'", params![x.min(y), x.max(y), topic])?;
    Ok(())
}
