use super::*;
use crate::db::{insert::insert_many, open_memory, papers::NewPaper};

fn paper(id: &str, authors: &[&str], source: &str) -> NewPaper {
    NewPaper { ext_id: id.into(), title: id.into(), source_name: Some(source.into()), author_names: authors.iter().map(|a| a.to_string()).collect(), ..Default::default() }
}

#[test]
fn groups_compatible_variants_with_evidence() {
    let mut conn = open_memory();
    let items = [
        paper("a", &["Rahman M", "Chen L"], "Radiology"),
        paper("b", &["Muhammad Rahman", "Chen L"], "Radiology"),
        paper("c", &["Rahman MZ", "Okafor C"], "PLOS ONE"),
        paper("d", &["Rahman MA"], "IEEE Access"),
        paper("e", &["Silva R"], "IEEE Access"),
        paper("f", &["Liu, Yanyan", "Liu, Ying"], "Radiology"),
        paper("g", &["Ying Liu"], "PLOS ONE"),
        paper("h", &["Sameer Antani", "Stefan Jaeger"], "Radiology"),
        paper("i", &["Antani, Sameer", "Jaeger, Stefan"], "PLOS ONE"),
    ];
    insert_many(&mut conn, &items, "Test").unwrap();
    let s = suggest(&conn).unwrap();
    let groups: Vec<Vec<&str>> = s.iter().map(|g| { let mut n: Vec<&str> = g.variants.iter().map(|v| v.name.as_str()).collect(); n.sort(); n }).collect();
    let rahman = groups.iter().find(|g| g.contains(&"Muhammad Rahman")).unwrap();
    assert!(rahman.contains(&"Rahman M"), "{groups:?}");
    assert!(!(rahman.contains(&"Rahman MA") && rahman.contains(&"Rahman MZ")), "conflicting initials never together");
    let liu = groups.iter().find(|g| g.iter().any(|n| n.contains("Liu"))).expect("a Liu suggestion");
    assert_eq!(liu.len(), 2, "Yanyan and Ying share a paper and differ in first name: {liu:?}");
    assert!(liu.contains(&"Ying Liu") && liu.contains(&"Liu, Ying"));
    let r = s.iter().find(|g| g.variants.iter().any(|v| v.name == "Muhammad Rahman")).unwrap();
    assert!(r.shared_coauthors >= 1 && r.shared_sources >= 1, "Chen L and Radiology appear with both");
    let antani = s.iter().find(|g| g.variants.iter().any(|v| v.name == "Sameer Antani")).unwrap();
    assert!(antani.reordered);
    assert_eq!(antani.shared_coauthors, 1, "Jaeger is matched across name orders");
    assert!(!r.reordered);
}

#[test]
fn scopus_ids_group_any_spelling_and_flag_separate_profiles() {
    use crate::db::papers::AuthorId;
    let mut conn = open_memory();
    let id = |s: &str, af: &str| AuthorId { scopus: Some(s.into()), afid: Some(af.into()) };
    let with_ids = |ext: &str, authors: &[&str], ids: Vec<AuthorId>| NewPaper { author_ids: ids, ..paper(ext, authors, "Radiology") };
    let items = [
        with_ids("a", &["Rahman, Mohammad"], vec![id("57200000001", "60000001")]),
        with_ids("b", &["Al-Rahman M.A."], vec![id("57200000001", "60000001")]),
        with_ids("c", &["Wang, Yan"], vec![id("57200000002", "60000002")]),
        with_ids("d", &["Wang Y"], vec![id("57200000003", "60000002")]),
        with_ids("e", &["Lee, J."], vec![id("57200000004", "60000003")]),
        with_ids("f", &["Lee, J."], vec![id("57200000005", "60000004")]),
        with_ids("g", &["Lee, Jisoo"], vec![id("57200000004", "60000003")]),
    ];
    insert_many(&mut conn, &items, "Test").unwrap();
    let s = suggest(&conn).unwrap();
    let rahman = s.iter().find(|g| g.variants.iter().any(|v| v.name == "Al-Rahman M.A.")).expect("grouped by the shared id despite the spelling");
    assert!(rahman.same_scopus_id && !rahman.different_scopus_ids);
    assert_eq!(rahman.shared_affiliations, 1);
    assert_eq!(s[0].variants.len(), 2, "the shared id ranks first");
    assert!(s[0].same_scopus_id);
    let wang = s.iter().find(|g| g.variants.iter().any(|v| v.name == "Wang Y")).expect("names still suggested by spelling");
    assert!(wang.different_scopus_ids && !wang.same_scopus_id);
    assert_eq!(wang.shared_affiliations, 1);
    let lee = s.iter().find(|g| g.variants.iter().any(|v| v.name == "Lee, Jisoo"));
    assert!(lee.is_none_or(|g| !g.same_scopus_id), "a short name written for two people is no id evidence");
}
