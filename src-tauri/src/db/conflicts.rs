//! Conflicting claims between two papers of a topic, as found by the AI and checked.

use crate::error::AppResult;
use rusqlite::{params, Connection};
use serde::Serialize;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Conflict {
    pub paper_a: i64,
    pub paper_b: i64,
    pub about: String,
    pub claim_a: String,
    pub claim_b: String,
}

/// Replaces the conflicts stored for a topic title.
pub fn replace(conn: &mut Connection, topic: &str, items: &[Conflict], model: &str) -> AppResult<()> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM topic_conflicts WHERE topic_title = ?1", params![topic])?;
    {
        let mut put = tx.prepare_cached(
            "INSERT INTO topic_conflicts (topic_title, paper_a, paper_b, about, claim_a, claim_b, model)
             SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7 WHERE EXISTS (SELECT 1 FROM papers WHERE id = ?2) AND EXISTS (SELECT 1 FROM papers WHERE id = ?3)",
        )?;
        for c in items {
            put.execute(params![topic, c.paper_a, c.paper_b, c.about, c.claim_a, c.claim_b, model])?;
        }
    }
    tx.commit()?;
    Ok(())
}

pub fn list(conn: &Connection, topic: &str) -> AppResult<Vec<Conflict>> {
    let mut stmt = conn.prepare("SELECT paper_a, paper_b, about, claim_a, claim_b FROM topic_conflicts WHERE topic_title = ?1 ORDER BY id")?;
    let rows = stmt.query_map(params![topic], |r| Ok(Conflict { paper_a: r.get(0)?, paper_b: r.get(1)?, about: r.get(2)?, claim_a: r.get(3)?, claim_b: r.get(4)? }))?;
    Ok(rows.collect::<Result<_, _>>()?)
}
