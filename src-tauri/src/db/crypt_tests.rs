use super::{encrypt_file, export, import_into, is_encrypted, is_plain, open_with};
use rusqlite::{Connection, OpenFlags};
use std::path::PathBuf;

const KEY: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
const OTHER: &str = "ffeeddccbbaa99887766554433221100ffeeddccbbaa99887766554433221100";

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("celah-crypt-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn plain_db(path: &PathBuf, title: &str) {
    let conn = Connection::open(path).unwrap();
    conn.execute_batch(&format!("PRAGMA journal_mode = WAL; CREATE TABLE papers (id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT); INSERT INTO papers (title) VALUES ('{title}'); PRAGMA user_version = 7;")).unwrap();
}

fn title(conn: &Connection) -> String {
    conn.query_row("SELECT title FROM papers", [], |r| r.get(0)).unwrap()
}

#[test]
fn encrypts_in_place_and_opens_only_with_the_key() {
    let d = dir("place");
    let path = d.join("celah.sqlite");
    plain_db(&path, "Cough audio for TB triage");
    encrypt_file(&path, KEY).unwrap();
    assert!(is_encrypted(&path) && !is_plain(&path));
    let raw = std::fs::read(&path).unwrap();
    assert!(!raw.windows(5).any(|w| w == b"Cough"), "no plain text left in the file");
    let conn = open_with(&path, OpenFlags::default(), Some(KEY)).unwrap();
    assert_eq!(title(&conn), "Cough audio for TB triage");
    assert_eq!(conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).unwrap(), 7);
    let wrong = open_with(&path, OpenFlags::SQLITE_OPEN_READ_ONLY, Some(OTHER)).unwrap();
    assert!(wrong.query_row("SELECT COUNT(*) FROM papers", [], |r| r.get::<_, i64>(0)).is_err());
    let none = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    assert!(none.query_row("SELECT COUNT(*) FROM papers", [], |r| r.get::<_, i64>(0)).is_err());
    encrypt_file(&path, KEY).unwrap();
    assert_eq!(title(&open_with(&path, OpenFlags::default(), Some(KEY)).unwrap()), "Cough audio for TB triage", "a second run leaves it alone");
}

#[test]
fn copies_stay_encrypted_and_exports_for_other_computers_are_plain() {
    let d = dir("copy");
    let path = d.join("celah.sqlite");
    plain_db(&path, "Lung sounds");
    encrypt_file(&path, KEY).unwrap();
    let conn = open_with(&path, OpenFlags::default(), Some(KEY)).unwrap();
    let local = d.join("local.sqlite");
    conn.execute("VACUUM main INTO ?1", [local.to_str().unwrap()]).unwrap();
    assert!(is_encrypted(&local), "a local copy keeps the key");
    let portable = d.join("portable.sqlite");
    export(&conn, &portable, None).unwrap();
    assert!(is_plain(&portable));
    let plain = Connection::open(&portable).unwrap();
    assert_eq!((title(&plain), plain.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).unwrap()), ("Lung sounds".into(), 7));
}

#[test]
fn restores_plain_and_encrypted_files_into_an_encrypted_database() {
    let d = dir("restore");
    let live_path = d.join("celah.sqlite");
    plain_db(&live_path, "Live");
    encrypt_file(&live_path, KEY).unwrap();
    let live = open_with(&live_path, OpenFlags::default(), Some(KEY)).unwrap();
    let backup = d.join("backup.sqlite");
    plain_db(&backup, "From backup");
    import_into(&live, &backup, None).unwrap();
    assert_eq!(title(&live), "From backup");
    let local = d.join("local.sqlite");
    plain_db(&local, "From local copy");
    encrypt_file(&local, KEY).unwrap();
    import_into(&live, &local, Some(KEY)).unwrap();
    assert_eq!(title(&live), "From local copy");
    assert!(is_encrypted(&live_path));
}

/// The fixture was written with SQLCipher 4.14, the engine of Celah 0.1.13, and `KEY`.
/// An engine that cannot read it would lock users out of their collections.
#[test]
fn opens_a_file_written_by_an_earlier_engine() {
    let path = dir("earlier").join("celah.sqlite");
    std::fs::write(&path, include_bytes!("fixtures/engine-0.1.13.bin")).unwrap();
    assert!(is_encrypted(&path));
    let conn = open_with(&path, OpenFlags::default(), Some(KEY)).unwrap();
    assert_eq!(title(&conn), "Cough audio");
    conn.execute("UPDATE papers SET title = 'Changed'", []).unwrap();
    drop(conn);
    assert_eq!(title(&open_with(&path, OpenFlags::default(), Some(KEY)).unwrap()), "Changed");
}
