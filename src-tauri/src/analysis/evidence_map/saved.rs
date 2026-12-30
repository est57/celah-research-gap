//! Cells saved as gaps, measured again on the current (filtered) collection.

use super::classify::{classify, Placed};
use super::{cross, search, Cell};
use crate::db::facets::{self, Axis, Mark};
use crate::error::AppResult;
use rusqlite::Connection;
use std::collections::HashMap;

pub struct SavedCell {
    pub key: String,
    pub topic: String,
    /// The two aspects and their categories, in the order of the aspects.
    pub axes: [String; 2],
    pub names: [String; 2],
    pub cell: Cell,
    pub documents: usize,
    /// Documents read on both aspects.
    pub both: usize,
    /// Documents of the cell, then those in only one of the categories; most cited first.
    pub inside: Vec<i64>,
    pub only: [Vec<i64>; 2],
    /// Terms of both categories, for finding related documents.
    pub words: Vec<String>,
}

/// Refuses a cell with a category no document (of the filtered collection) falls in.
pub fn both_used(conn: &Connection, x: i64, y: i64) -> AppResult<()> {
    let axes = facets::axes(conn)?;
    let used: Vec<&Axis> = axes.iter().filter(|a| a.values.iter().any(|v| v.id == Some(x) || v.id == Some(y))).collect();
    let placed = classify(conn, &used)?;
    let some = |id: i64| placed.iter().any(|p| p.axes.iter().any(|a| a.has(Some(id))));
    if some(x) && some(y) {
        return Ok(());
    }
    facets::invalid(crate::tr!("salah satu kategorinya belum memiliki dokumen dalam koleksi, sehingga celah ini belum memiliki dasar", "one of its categories has no documents in the collection yet, so this gap has nothing to rest on"))
}

pub fn saved(conn: &Connection) -> AppResult<Vec<SavedCell>> {
    let marks: Vec<_> = facets::cells(conn)?.into_iter().filter(|c| c.mark == Mark::Gap).collect();
    if marks.is_empty() {
        return Ok(Vec::new());
    }
    let axes = facets::axes(conn)?;
    let holds = |a: &Axis, id: i64| a.values.iter().any(|v| v.id == Some(id));
    let used: Vec<&Axis> = axes.iter().filter(|a| marks.iter().any(|m| holds(a, m.a) || holds(a, m.b))).collect();
    let mut placed = classify(conn, &used)?;
    let cited: HashMap<i64, i64> = conn.prepare("SELECT id, cited_by FROM papers")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
    placed.sort_by_key(|p| (-cited.get(&p.paper).copied().unwrap_or(0), p.paper));

    let mut out = Vec::new();
    for m in marks {
        // The aspect listed first gives the row.
        let sides: Vec<(usize, Axis)> = used.iter().enumerate().filter_map(|(i, a)| {
            let v = a.values.iter().find(|v| v.id == Some(m.a) || v.id == Some(m.b))?;
            Some((i, Axis { values: vec![v.clone()], ..(*a).clone() }))
        }).collect();
        let [(i, row), (j, col)] = sides.as_slice() else { continue };
        let docs: Vec<Placed> = placed.iter().map(|p| Placed { paper: p.paper, axes: vec![p.axes[*i].clone(), p.axes[*j].clone()] }).collect();
        let mut map = cross(row, col, &docs);
        let (r, c) = (row.values[0].id, col.values[0].id);
        let ids = |x: bool, y: bool| docs.iter().filter(|p| p.axes[0].has(r) == x && p.axes[1].has(c) == y).map(|p| p.paper).collect();
        out.push(SavedCell {
            key: m.key,
            topic: m.topic,
            axes: [row.name.clone(), col.name.clone()],
            names: [row.values[0].name.clone(), col.values[0].name.clone()],
            cell: map.cells.remove(0).remove(0),
            documents: map.documents,
            both: map.both,
            inside: ids(true, true),
            only: [ids(true, false), ids(false, true)],
            words: [search::words(row), search::words(col)].concat(),
        });
    }
    Ok(out)
}
