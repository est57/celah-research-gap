//! What AI read in a document on an axis: categories, each with the sentence it rests on.
//! It fills only what is still unread, and an entry of the researcher always goes first.

use super::invalid;
use crate::error::AppResult;
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Listed,
    /// States something that is none of the categories.
    Other,
    /// Read, and it does not say.
    None,
    /// The answer came without a quote that is in the text, so nothing is known.
    Rejected,
}

impl Outcome {
    const ALL: [(Outcome, &'static str); 4] = [(Outcome::Listed, "listed"), (Outcome::Other, "other"), (Outcome::None, "none"), (Outcome::Rejected, "rejected")];

    fn name(self) -> &'static str {
        Self::ALL.iter().find(|(o, _)| *o == self).map_or("rejected", |(_, n)| n)
    }

    fn of(name: &str) -> Self {
        Self::ALL.iter().find(|(_, n)| *n == name).map_or(Outcome::Rejected, |(o, _)| *o)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AiAnswer {
    pub outcome: Outcome,
    /// (category id, quote); empty unless `Listed`.
    pub values: Vec<(i64, String)>,
    /// The quote behind `Other`.
    pub quote: String,
}

/// Answers on an axis, by document id.
pub fn ai_answers(conn: &Connection, axis: i64) -> AppResult<HashMap<i64, AiAnswer>> {
    let mut out = HashMap::new();
    let mut stmt = conn.prepare("SELECT paper_id, outcome, quote FROM facet_ai WHERE axis_id = ?1")?;
    for row in stmt.query_map(params![axis], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))? {
        let (paper, outcome, quote) = row?;
        out.insert(paper, AiAnswer { outcome: Outcome::of(&outcome), values: Vec::new(), quote });
    }
    let mut stmt = conn.prepare("SELECT a.paper_id, v.id, a.quote FROM facet_ai_values a JOIN facet_values v ON v.id = a.value_id WHERE v.axis_id = ?1 ORDER BY v.position, v.id")?;
    for row in stmt.query_map(params![axis], |r| Ok((r.get::<_, i64>(0)?, (r.get::<_, i64>(1)?, r.get::<_, String>(2)?))))? {
        let (paper, value) = row?;
        if let Some(a) = out.get_mut(&paper) {
            a.values.push(value);
        }
    }
    Ok(out)
}

/// Stores one answer. A document or axis deleted meanwhile is skipped.
pub fn save_ai(conn: &Connection, paper: i64, axis: i64, answer: &AiAnswer, model: &str) -> AppResult<()> {
    let exists = conn.query_row("SELECT 1 FROM papers p, facet_axes a WHERE p.id = ?1 AND a.id = ?2", params![paper, axis], |_| Ok(())).optional()?;
    if exists.is_none() {
        return Ok(());
    }
    remove(conn, paper, axis)?;
    conn.execute("INSERT INTO facet_ai (paper_id, axis_id, outcome, quote, model) VALUES (?1, ?2, ?3, ?4, ?5)", params![paper, axis, answer.outcome.name(), answer.quote, model])?;
    for (value, quote) in &answer.values {
        conn.execute("INSERT OR IGNORE INTO facet_ai_values (paper_id, value_id, quote) SELECT ?1, id, ?3 FROM facet_values WHERE id = ?2 AND axis_id = ?4", params![paper, value, quote, axis])?;
    }
    Ok(())
}

fn remove(conn: &Connection, paper: i64, axis: i64) -> AppResult<()> {
    conn.execute("DELETE FROM facet_ai_values WHERE paper_id = ?1 AND value_id IN (SELECT id FROM facet_values WHERE axis_id = ?2)", params![paper, axis])?;
    conn.execute("DELETE FROM facet_ai WHERE paper_id = ?1 AND axis_id = ?2", params![paper, axis])?;
    Ok(())
}

/// Removes every answer on an axis; those documents are unread again unless the text says it.
pub fn clear_ai(conn: &mut Connection, axes: &[i64]) -> AppResult<usize> {
    if axes.is_empty() || axes.len() > super::MAX_AXES {
        return invalid(crate::tr!("aspek tidak ditemukan", "aspect not found"));
    }
    let tx = conn.transaction()?;
    let mut removed = 0;
    for axis in axes {
        tx.execute("DELETE FROM facet_ai_values WHERE value_id IN (SELECT id FROM facet_values WHERE axis_id = ?1)", params![axis])?;
        removed += tx.execute("DELETE FROM facet_ai WHERE axis_id = ?1", params![axis])?;
    }
    tx.commit()?;
    Ok(removed)
}

/// After the categories changed: "not stated" and "none of these" were answers to the old
/// list, so those documents may be read again.
pub(super) fn forget_open(conn: &Connection, axis: i64) -> AppResult<()> {
    conn.execute("DELETE FROM facet_ai WHERE axis_id = ?1 AND outcome <> 'listed'", params![axis])?;
    Ok(())
}

/// Before a category is deleted: a document with no other category becomes unread.
pub(super) fn forget_value(conn: &Connection, axis: i64, value: i64) -> AppResult<()> {
    conn.execute("DELETE FROM facet_ai_values WHERE value_id = ?1", params![value])?;
    conn.execute(
        "DELETE FROM facet_ai WHERE axis_id = ?1 AND outcome = 'listed' AND NOT EXISTS
         (SELECT 1 FROM facet_ai_values f JOIN facet_values v ON v.id = f.value_id WHERE f.paper_id = facet_ai.paper_id AND v.axis_id = ?1)",
        params![axis],
    )?;
    Ok(())
}

/// Hands the answers of a merged duplicate to the record kept, on axes it has none for.
pub(super) fn move_to(conn: &Connection, keep: i64, drop: i64) -> AppResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO facet_ai_values (paper_id, value_id, quote)
         SELECT ?1, f.value_id, f.quote FROM facet_ai_values f JOIN facet_values v ON v.id = f.value_id
         WHERE f.paper_id = ?2 AND v.axis_id NOT IN (SELECT axis_id FROM facet_ai WHERE paper_id = ?1)",
        params![keep, drop],
    )?;
    conn.execute("INSERT OR IGNORE INTO facet_ai (paper_id, axis_id, outcome, quote, model, created_at) SELECT ?1, axis_id, outcome, quote, model, created_at FROM facet_ai WHERE paper_id = ?2", params![keep, drop])?;
    conn.execute("DELETE FROM facet_ai_values WHERE paper_id = ?1", params![drop])?;
    conn.execute("DELETE FROM facet_ai WHERE paper_id = ?1", params![drop])?;
    Ok(())
}
