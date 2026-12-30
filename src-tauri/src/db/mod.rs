pub mod analysis_conn;
pub mod author_ids;
pub mod author_merge;
pub mod author_suggest;
pub mod checks;
pub mod duplicates;
pub mod enrich;
pub mod filter;
pub mod filter_options;
pub mod ideas;
pub mod fill;
pub mod meta_fill;
pub mod matrix;
pub mod insert;
pub mod papers;
pub mod quality;
pub mod quick_search;
pub mod remove;
pub mod review_history;
pub mod reviews;
mod schema;
mod schema_late;
mod schema_screening;
mod schema_dual;
mod schema_oa;
mod schema_watch;
mod schema_notes;
mod schema_names;
mod schema_mine;
mod schema_meta;
mod schema_matrix;
mod schema_ai;
mod schema_auto;
mod schema_drafts;
mod schema_deep;
mod schema_agent;
mod schema_audit;
mod schema_scopus;
mod schema_retract;
mod schema_pdf;
mod schema_pdf_ai;
mod schema_models;
mod schema_facets;
pub mod facets;
pub mod pdf_ai;
pub mod pdf_quotes;
pub mod retractions;
pub mod scopus_refs;
pub mod scopus_serials;
pub mod agreement;
pub mod ai_models;
pub mod ai_usage;
pub mod search_log;
pub mod agent_log;
pub mod deep_checks;
pub mod conflicts;
pub mod review_drafts;
pub mod matrix_ai;
pub mod ai_screening;
pub mod embeddings;
pub mod workflow_marks;
pub mod own_themes;
pub mod notes;
pub mod full_names;
pub mod watches;
pub mod oa;
pub mod screening;
pub mod prisma;
pub mod stats;
pub mod sjr;
pub mod synonyms;
pub mod text_refs;
pub mod workflow;
pub mod crypt;
pub mod crypt_init;
#[cfg(test)]
mod crypt_live;
#[cfg(test)]
mod upgrade_tests;

use crate::error::AppResult;
use rusqlite::Connection;
use std::path::Path;

pub fn open(path: &Path) -> AppResult<Connection> {
    let mut conn = crypt::open_rw(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    migrate(&mut conn)?;
    Ok(conn)
}

/// Schema version of a fully migrated database.
pub const SCHEMA_VERSION: i64 = schema::MIGRATIONS.len() as i64;

/// Applies pending migrations, each in its own transaction.
pub fn migrate(conn: &mut Connection) -> AppResult<()> {
    let current: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    for (i, sql) in schema::MIGRATIONS.iter().enumerate().skip(current.max(0) as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (i + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
pub fn open_memory() -> Connection {
    let mut conn = Connection::open_in_memory().expect("in-memory db");
    // Same as the real database, so cascading deletes are exercised by tests.
    conn.pragma_update(None, "foreign_keys", "ON").expect("foreign keys");
    migrate(&mut conn).expect("migrations");
    conn
}
