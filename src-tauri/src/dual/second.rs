//! The second researcher's side: opening the documents in an empty project, and the file
//! with the decisions to send back.

use super::file::{self, Body, Decision, Doc};
use crate::db::{ai_screening, fill, insert};
use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection};

/// Origin shown for documents that came from a colleague.
pub const ORIGIN: &str = "Celah";

/// Adds the documents to an empty project; returns how many documents it now has.
pub fn open(conn: &mut Connection, token: &str, criteria: &str, documents: &[Doc]) -> AppResult<usize> {
    let busy: bool = conn.query_row("SELECT EXISTS (SELECT 1 FROM papers) OR EXISTS (SELECT 1 FROM dual_set)", [], |r| r.get(0))?;
    if busy {
        return Err(AppError::Invalid(crate::tr!(
            "berkas dari rekan hanya dapat dibuka di proyek kosong. Buat proyek baru dari menu di sebelah logo, lalu buka berkas ini lagi",
            "a colleague's file can only be opened in an empty project. Create a new project from the menu next to the logo, then open this file again"
        ).into()));
    }
    let items: Vec<_> = documents.iter().map(Doc::paper).collect();
    let (inserted, _) = insert::insert_many(conn, &items, ORIGIN)?;
    let tx = conn.transaction()?;
    tx.execute("INSERT INTO dual_set (id, token, role, share) VALUES (1, ?1, 'second', 100)", params![token])?;
    for (doc, item) in documents.iter().zip(&items) {
        if let Some(id) = fill::existing(&tx, item)? {
            tx.execute("INSERT INTO dual_docs (ref, paper_id) VALUES (?1, ?2)", params![doc.reference, id])?;
        }
    }
    tx.commit()?;
    // Criteria the rules do not accept are left out; the documents are what matters.
    let _ = ai_screening::set_criteria(conn, criteria);
    Ok(inserted)
}

/// The decisions made so far, for the first researcher.
pub fn result(conn: &Connection) -> AppResult<(Vec<u8>, usize)> {
    let set = super::set(conn)?.filter(|s| s.role == "second");
    let mut stmt = conn.prepare("SELECT d.ref, s.decision, s.reason, s.note FROM dual_docs d JOIN screening s ON s.paper_id = d.paper_id ORDER BY d.ref")?;
    let decisions = stmt
        .query_map([], |r| Ok(Decision { reference: r.get(0)?, decision: r.get(1)?, reason: r.get(2)?, note: r.get(3)? }))?
        .collect::<Result<Vec<_>, _>>()?;
    let n = decisions.len();
    match set {
        Some(set) if n > 0 => Ok((file::write(&set.token, Body::Result { decisions })?, n)),
        _ => Err(AppError::Invalid(crate::tr!("belum ada keputusan yang dapat dikirim", "there are no decisions to send yet").into())),
    }
}
