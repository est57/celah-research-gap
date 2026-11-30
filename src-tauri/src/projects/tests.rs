use super::*;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("celah-projects-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn creates_lists_renames_and_deletes_projects() {
    let dir = temp_dir("crud");
    let mut r = load(&dir);
    assert_eq!((r.current.as_str(), r.names.len()), (MAIN, 1));
    let a = create(&dir, &mut r, "Skripsi TB").unwrap();
    let b = create(&dir, &mut r, "Skripsi TB").unwrap();
    assert_eq!((a.as_str(), b.as_str()), ("skripsi-tb", "skripsi-tb-2"));
    assert!(path_of(&dir, &a).unwrap().exists());
    assert_eq!(list(&dir, &r).len(), 3);
    rename(&dir, &mut r, &a, "Artikel jurnal").unwrap();
    assert_eq!(load(&dir).names[&a], "Artikel jurnal", "the registry is saved");
    delete(&dir, &mut r, &b).unwrap();
    assert!(!path_of(&dir, &b).unwrap().exists());
    r.current = a.clone();
    assert!(delete(&dir, &mut r, &a).is_err(), "the open project stays");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn refuses_paths_outside_the_folder_and_bad_registries() {
    let dir = temp_dir("safe");
    assert!(path_of(&dir, "../celah").is_err());
    assert!(path_of(&dir, "A").is_err());
    let mut r = load(&dir);
    assert!(create(&dir, &mut r, "").is_err());
    assert!(create(&dir, &mut r, "a\u{0}b").is_err());
    assert_eq!(create(&dir, &mut r, "!!!").unwrap(), "proyek");
    std::fs::write(dir.join(REGISTRY), r#"{"current":"../x","names":{"../x":"evil"}}"#).unwrap();
    let back = load(&dir);
    assert_eq!((back.current.as_str(), back.names.len()), (MAIN, 1), "a tampered registry falls back to the main project");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn deletes_the_main_and_the_last_project_with_a_copy_kept() {
    let dir = temp_dir("main");
    let mut r = load(&dir);
    drop(db::open(&path_of(&dir, MAIN).unwrap()).unwrap());
    // The open last project: an empty one takes its place.
    let next = successor(&dir, &mut r, MAIN).unwrap();
    assert_ne!(next, MAIN);
    r.current = next.clone();
    keep_copy(&dir, MAIN, None).unwrap();
    delete(&dir, &mut r, MAIN).unwrap();
    assert!(!path_of(&dir, MAIN).unwrap().exists());
    let back = load(&dir);
    assert_eq!((back.current.as_str(), back.names.len()), (next.as_str(), 1), "the main project stays deleted");
    for _ in 0..5 {
        keep_copy(&dir, &next, None).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(1100));
    }
    assert_eq!(std::fs::read_dir(dir.join(remove::TRASH)).unwrap().count(), 3, "only the newest copies are kept");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn imports_a_project_file_from_another_computer() {
    let dir = temp_dir("import");
    let mut r = load(&dir);
    let source = dir.join("dari-laptop.celah");
    {
        let mut conn = db::open(&source).unwrap();
        let p = crate::db::papers::NewPaper { ext_id: "x:1".into(), title: "Cough audio".into(), ..Default::default() };
        crate::db::insert::insert_many(&mut conn, &[p], "Test").unwrap();
    }
    let id = create_from(&dir, &mut r, "dari laptop", Some(&source)).unwrap();
    let info = list(&dir, &r);
    assert_eq!(info.iter().find(|p| p.id == id).map(|p| p.documents), Some(1));
    assert!(create_from(&dir, &mut r, "rusak", Some(&dir.join("tidak-ada.celah"))).is_err());
    assert!(!path_of(&dir, "rusak").unwrap().exists(), "a failed import leaves no file behind");
    let _ = std::fs::remove_dir_all(&dir);
}
