//! Compares a real encrypted data folder with its plain copy. Run by hand:
//! CELAH_PLAIN=<copy>/celah.sqlite CELAH_ENC=<data>/celah.sqlite cargo test crypt_live -- --ignored --nocapture
#[test]
#[ignore]
fn encrypted_copy_has_every_row() {
    use rusqlite::OpenFlags;
    let plain = std::path::PathBuf::from(std::env::var("CELAH_PLAIN").unwrap());
    let enc = std::path::PathBuf::from(std::env::var("CELAH_ENC").unwrap());
    let key = crate::secrets::db_key().unwrap().expect("key in keychain");
    let a = rusqlite::Connection::open_with_flags(&plain, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let b = super::crypt::open_with(&enc, OpenFlags::SQLITE_OPEN_READ_ONLY, Some(&key)).unwrap();
    let tables: Vec<String> = a.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name").unwrap()
        .query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
    let mut differ = 0;
    for t in &tables {
        let q = format!("SELECT COUNT(*) FROM \"{t}\"");
        let (x, y): (i64, i64) = (a.query_row(&q, [], |r| r.get(0)).unwrap(), b.query_row(&q, [], |r| r.get(0)).unwrap());
        if x != y { differ += 1; println!("DIFF {t}: {x} vs {y}"); }
    }
    let v = |c: &rusqlite::Connection| c.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).unwrap();
    println!("{} tables, {} differ, papers {}, schema {} vs {}", tables.len(), differ, b.query_row("SELECT COUNT(*) FROM papers", [], |r| r.get::<_, i64>(0)).unwrap(), v(&a), v(&b));
    println!("integrity: {}", b.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0)).unwrap());
    assert_eq!(differ, 0);
}
