//! Abstract embeddings for semantic topics, stored as little-endian f32 blobs per model.

use crate::error::AppResult;
use rusqlite::{params, Connection};

/// Documents (id, text) without an embedding of `model`, skipping those excluded at screening.
pub fn waiting(conn: &Connection, model: &str, limit: i64) -> AppResult<Vec<(i64, String)>> {
    let mut stmt = conn.prepare(
        "SELECT p.id, p.title || '. ' || COALESCE(p.abstract, '') FROM papers p
         WHERE NOT EXISTS (SELECT 1 FROM paper_embeddings e WHERE e.paper_id = p.id AND e.model = ?1)
           AND p.id NOT IN (SELECT paper_id FROM screening WHERE decision = 'exclude')
         ORDER BY p.id LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![model, limit], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn remaining(conn: &Connection, model: &str) -> AppResult<i64> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FROM papers p WHERE NOT EXISTS (SELECT 1 FROM paper_embeddings e WHERE e.paper_id = p.id AND e.model = ?1)
           AND p.id NOT IN (SELECT paper_id FROM screening WHERE decision = 'exclude')",
        params![model],
        |r| r.get(0),
    )?)
}

pub fn save(conn: &mut Connection, model: &str, items: &[(i64, Vec<f32>)]) -> AppResult<()> {
    let tx = conn.transaction()?;
    {
        let mut put = tx.prepare_cached("INSERT OR REPLACE INTO paper_embeddings (paper_id, model, vector) SELECT id, ?2, ?3 FROM papers WHERE id = ?1")?;
        for (id, v) in items {
            let blob: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
            put.execute(params![id, model, blob])?;
        }
    }
    tx.commit()?;
    Ok(())
}

/// Embeddings of the documents `conn` can see (on the analysis connection: the filtered set).
pub fn load(conn: &Connection, model: &str) -> AppResult<Vec<(i64, Vec<f32>)>> {
    let mut stmt = conn.prepare("SELECT e.paper_id, e.vector FROM main.paper_embeddings e JOIN papers p ON p.id = e.paper_id WHERE e.model = ?1 ORDER BY e.paper_id")?;
    let rows = stmt.query_map(params![model], |r| {
        let blob: Vec<u8> = r.get(1)?;
        Ok((r.get(0)?, blob.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect()))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
