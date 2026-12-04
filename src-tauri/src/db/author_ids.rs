//! Scopus author and affiliation ids of stored documents. A document stored earlier from
//! another source gets the ids when a Scopus record of it arrives, provided both list the
//! same number of authors, so positions line up.

use super::insert::name_key;
use super::papers::NewPaper;
use crate::error::AppResult;
use rusqlite::{params, Transaction};

/// Adds the Scopus ids of `p` to stored document `id` where none is set yet: institution
/// ids by matching institution key, author ids by byline position.
pub fn backfill(tx: &Transaction, id: i64, p: &NewPaper) -> AppResult<()> {
    let mut afid = tx.prepare_cached("UPDATE paper_affiliations SET scopus_afid = COALESCE(scopus_afid, ?3) WHERE paper_id = ?1 AND name_key = ?2")?;
    for a in p.affiliations.iter().filter(|a| a.scopus_afid.is_some()) {
        afid.execute(params![id, a.key, a.scopus_afid])?;
    }
    if p.author_ids.is_empty() || p.author_ids.len() != p.author_names.len() {
        return Ok(());
    }
    let stored: Vec<String> = tx
        .prepare_cached("SELECT name FROM paper_authors WHERE paper_id = ?1 ORDER BY position")?
        .query_map(params![id], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    if stored.len() != p.author_ids.len() {
        return Ok(());
    }
    let mut set = tx.prepare_cached(
        "UPDATE paper_authors SET scopus_id = COALESCE(scopus_id, ?3), scopus_afid = COALESCE(scopus_afid, ?4)
         WHERE paper_id = ?1 AND position = ?2",
    )?;
    for (pos, ids) in p.author_ids.iter().enumerate() {
        // Sources may order a byline differently; an id goes only to a name it fits.
        if (ids.scopus.is_some() || ids.afid.is_some()) && same_person(&stored[pos], &p.author_names[pos]) {
            set.execute(params![id, pos as i64, ids.scopus, ids.afid])?;
        }
    }
    Ok(())
}

/// Two writings of a name share a word of two letters or more, normally the family name.
fn same_person(a: &str, b: &str) -> bool {
    let (a, b) = (name_key(a), name_key(b));
    a.split(' ').filter(|w| w.chars().count() >= 2).any(|w| b.split(' ').any(|v| v == w))
}

#[cfg(test)]
mod tests {
    use crate::db::{insert::insert_many, open_memory, papers::{AuthorId, NewPaper}};

    #[test]
    fn stores_ids_and_fills_them_in_for_documents_from_other_sources() {
        let mut conn = open_memory();
        let id = |s: &str| AuthorId { scopus: Some(s.into()), afid: None };
        let p = |ext: &str, names: &[&str], ids: Vec<AuthorId>| NewPaper {
            ext_id: ext.into(), title: "Cough audio for TB triage".into(), doi: Some("10.1/x".into()), year: Some(2024),
            author_names: names.iter().map(|n| n.to_string()).collect(), author_ids: ids, ..Default::default()
        };
        insert_many(&mut conn, &[p("openalex:W1", &["Liu X", "Wang Y"], Vec::new())], "OpenAlex").unwrap();
        insert_many(&mut conn, &[p("scopus:2-s2.0-1", &["Liu, Xiaoming", "Wang, Yan"], vec![id("57203456789"), AuthorId::default()])], "Scopus").unwrap();
        let ids = |c: &rusqlite::Connection| -> Vec<Option<String>> {
            c.prepare("SELECT scopus_id FROM paper_authors ORDER BY position").unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
        };
        assert_eq!(ids(&conn), vec![Some("57203456789".to_string()), None]);
        // A record with a different byline length does not touch the stored ids.
        insert_many(&mut conn, &[p("scopus:2-s2.0-1", &["Liu X"], vec![id("99999")])], "Scopus").unwrap();
        assert_eq!(ids(&conn)[0].as_deref(), Some("57203456789"));
        // A byline in another order gets no ids at all.
        let other = |ext: &str, names: &[&str], ids: Vec<AuthorId>| NewPaper { title: "Lung sound triage".into(), doi: Some("10.1/y".into()), ..p(ext, names, ids) };
        insert_many(&mut conn, &[other("openalex:W2", &["Chen A", "Zhou B"], Vec::new())], "OpenAlex").unwrap();
        insert_many(&mut conn, &[other("scopus:2-s2.0-2", &["Zhou, Bin", "Chen, An"], vec![id("111111"), id("222222")])], "Scopus").unwrap();
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM paper_authors WHERE scopus_id IN ('111111', '222222')", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 0);
    }
}
