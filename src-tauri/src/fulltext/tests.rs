use super::{check, quotes, title_found};

fn pages(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn finds_quotes_with_their_page_and_stops_at_the_references() {
    let doc = pages(&[
        "Deep learning for TB\n\nWe trained a model on chest radiographs and tested it.",
        "4.2. Limitations\n\nThis study has several limitations. First, only frontal radio-\ngraphs were used. The rest went well.\n\nFuture work should test field data\nfrom primary care clinics.",
        "Simpulan\n\nPenelitian selanjutnya perlu melibatkan lebih banyak rumah sakit.\n\nReferences\n\n1. Doe J. Future research in imaging: an agenda for everyone. 2020.",
    ]);
    let got = quotes(&doc);
    let short: Vec<(usize, &str, &str)> = got.iter().map(|q| (q.page, q.kind, q.text.as_str())).collect();
    assert_eq!(short, [
        (2, "limitation", "This study has several limitations. First, only frontal radiographs were used."),
        (2, "gap", "Future work should test field data from primary care clinics."),
        (3, "gap", "Penelitian selanjutnya perlu melibatkan lebih banyak rumah sakit."),
    ]);
}

#[test]
fn a_limitation_of_other_work_is_not_quoted() {
    let doc = pages(&["The major limitation is that language models are unidirectional, and this limits the choice of architectures.\n\nWe identify three limitations of this comparison."]);
    assert_eq!(quotes(&doc).iter().map(|q| q.text.as_str()).collect::<Vec<_>>(), ["We identify three limitations of this comparison."]);
}

#[test]
fn refuses_scans_and_oversized_input() {
    assert!(check(&[]).is_err());
    assert!(check(&pages(&["", "12"])).is_err(), "a scan has no text");
    assert!(check(&vec!["a".repeat(600); 601]).is_err());
    assert!(check(&pages(&[&"kata ".repeat(200)])).is_ok());
}

#[test]
fn notices_a_file_of_another_article() {
    let doc = pages(&["Automated Tuberculo-\nsis Detection\nwith Deep Learning"]);
    assert!(title_found("Automated tuberculosis detection with deep learning", &doc));
    assert!(!title_found("Soil carbon under maize rotation systems", &doc));
}

/// Page texts read from real PDFs. Run with: CELAH_PAGES=file.json cargo test real_pages -- --ignored --nocapture
#[test]
#[ignore]
fn real_pages() {
    for path in std::env::var("CELAH_PAGES").unwrap().split(',') {
        let doc: Vec<String> = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        check(&doc).unwrap();
        println!("== {path}: {} pages", doc.len());
        let sent = super::ai::sent(&doc);
        println!("sent to AI: {} pages, {} characters", sent.len(), sent.iter().map(|p| p.chars().count()).sum::<usize>());
        let index = super::locate::Index::new(&sent);
        for q in quotes(&doc) {
            println!("p{} [{}] {}", q.page, q.kind, q.text);
            assert_eq!(index.find(&q.text, 1).map(|f| f.0), Some(q.page), "every quote is found again");
        }
    }
}
