//! The first researcher's side: choosing the documents, taking in the second researcher's
//! decisions, and settling the differences.

use super::file::{self, Body, Decision, Doc};
use super::MAX_DOCS;
use crate::db::{ai_screening, screening};
use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection, OptionalExtension};

/// Percent of the collection the second researcher screens.
pub const SHARES: [i64; 3] = [100, 25, 10];

fn invalid<T>(text: String) -> AppResult<T> {
    Err(AppError::Invalid(text))
}

/// Draws a new set, replacing the previous one and its results.
pub fn start(conn: &mut Connection, share: i64) -> AppResult<()> {
    if !SHARES.contains(&share) {
        return invalid(crate::tr!("bagian dokumen tidak dikenal", "unknown share of documents").into());
    }
    if super::set(conn)?.is_some_and(|s| s.role == "second") {
        return invalid(crate::tr!("proyek ini berisi dokumen dari rekan Anda; kirim skrining dari proyek Anda sendiri", "this project holds documents from your colleague; send a screening from your own project").into());
    }
    let total: i64 = conn.query_row("SELECT COUNT(*) FROM papers", [], |r| r.get(0))?;
    let size = (total * share + 99) / 100;
    if total == 0 || size > MAX_DOCS as i64 {
        return invalid(crate::tr!(format!("jumlah dokumen harus 1 sampai {MAX_DOCS}"), format!("the number of documents must be 1 to {MAX_DOCS}")));
    }
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM dual_docs", [])?;
    tx.execute("INSERT OR REPLACE INTO dual_set (id, token, role, share) VALUES (1, lower(hex(randomblob(16))), 'first', ?1)", params![share])?;
    tx.execute("INSERT INTO dual_docs (ref, paper_id) SELECT id, id FROM papers ORDER BY random() LIMIT ?1", params![size])?;
    tx.commit()?;
    Ok(())
}

/// The file for the second researcher: the documents and the criteria, no decisions.
pub fn task(conn: &Connection) -> AppResult<(Vec<u8>, usize)> {
    let Some(set) = super::set(conn)?.filter(|s| s.role == "first") else {
        return invalid(crate::tr!("belum ada dokumen yang dipilih untuk dikirim", "no documents have been chosen to send yet").into());
    };
    let mut stmt = conn.prepare(
        "SELECT d.ref, p.ext_id, p.doi, p.title, p.year, p.authors, p.source_name, p.doc_type, p.abstract, p.keywords
         FROM dual_docs d JOIN papers p ON p.id = d.paper_id ORDER BY d.ref",
    )?;
    let documents = stmt
        .query_map([], |r| {
            Ok(Doc { reference: r.get(0)?, ext_id: r.get(1)?, doi: r.get(2)?, title: r.get(3)?, year: r.get(4)?, authors: r.get(5)?, source: r.get(6)?, doc_type: r.get(7)?, abstract_text: r.get(8)?, keywords: r.get(9)? })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let n = documents.len();
    Ok((file::write(&set.token, Body::Task { criteria: ai_screening::criteria(conn)?, documents })?, n))
}

/// Stores the second researcher's decisions; returns how many were new. The own decisions
/// are fixed at that moment, so they cannot be shaped by what the other one decided.
pub fn receive(conn: &mut Connection, token: &str, decisions: &[Decision]) -> AppResult<usize> {
    if !super::set(conn)?.is_some_and(|s| s.role == "first" && s.token == token) {
        return invalid(crate::tr!("hasil ini bukan untuk dokumen yang terakhir dikirim dari proyek ini", "these results do not belong to the documents last sent from this project").into());
    }
    let open: i64 = conn.query_row("SELECT COUNT(*) FROM dual_docs d LEFT JOIN screening s ON s.paper_id = d.paper_id WHERE d.first IS NULL AND s.decision IS NULL", [], |r| r.get(0))?;
    if open > 0 {
        return invalid(crate::tr!(
            format!("{open} dokumen yang Anda kirim belum Anda saring. Selesaikan terlebih dahulu agar kedua penilaian tetap terpisah"),
            format!("you have not screened {open} of the documents you sent. Finish them first so both screenings stay independent")
        ));
    }
    let tx = conn.transaction()?;
    let mut added = 0;
    {
        let mut put = tx.prepare("UPDATE dual_docs SET second = ?2, second_reason = ?3, second_note = ?4 WHERE ref = ?1 AND second IS NULL")?;
        for d in decisions {
            added += put.execute(params![d.reference, d.decision, d.reason, d.note])?;
        }
        tx.execute("UPDATE dual_docs SET first = (SELECT decision FROM screening s WHERE s.paper_id = dual_docs.paper_id) WHERE first IS NULL", [])?;
    }
    tx.commit()?;
    Ok(added)
}

/// Settles a difference with the final decision, which becomes the screening decision.
pub fn resolve(conn: &mut Connection, paper_id: i64, decision: &str) -> AppResult<()> {
    if !matches!(decision, "include" | "exclude") {
        return invalid(crate::tr!("keputusan tidak dikenal", "unknown decision").into());
    }
    let found: Option<(String, String, String, Option<String>)> = conn
        .query_row(
            "SELECT d.second, d.second_reason, d.second_note, s.decision FROM dual_docs d LEFT JOIN screening s ON s.paper_id = d.paper_id
             WHERE d.paper_id = ?1 AND d.first <> d.second",
            params![paper_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((second, reason, note, current)) = found else {
        return invalid(crate::tr!("dokumen ini tidak memiliki perbedaan keputusan", "this document has no differing decisions").into());
    };
    // An unchanged decision keeps the researcher's own reason and note.
    if current.as_deref() != Some(decision) {
        let (reason, note) = match (decision, second.as_str()) {
            ("exclude", "exclude") => (reason.as_str(), note.as_str()),
            ("exclude", _) => ("other", ""),
            _ => ("", ""),
        };
        screening::set(conn, &[paper_id], Some(decision), reason, note)?;
    }
    conn.execute("UPDATE dual_docs SET resolved_at = datetime('now') WHERE paper_id = ?1", params![paper_id])?;
    Ok(())
}
