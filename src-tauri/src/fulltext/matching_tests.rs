use super::{find, Known, Match};

const TB: &str = "Automated detection of tuberculosis with deep learning";

fn known(id: i64, doi: &str, title: &str) -> Known {
    Known { id, doi: (!doi.is_empty()).then(|| doi.to_string()), title: title.into() }
}

fn library() -> Vec<Known> {
    vec![
        known(1, "10.1234/tb.1", TB),
        known(2, "10.1234/tb.12", "Automated detection of tuberculosis with deep learning: a systematic review"),
        known(3, "", "Soil carbon under maize rotation systems in Java"),
        known(4, "10.1234/short", "Deep learning"),
    ]
}

fn run(pages: &[&str]) -> Match {
    find(&pages.iter().map(|p| p.to_string()).collect::<Vec<_>>(), &library())
}

#[test]
fn the_title_at_the_top_is_enough_even_when_broken_over_lines() {
    assert_eq!(run(&["RESEARCH ARTICLE\n\nSoil carbon under maize rota-\ntion systems\nin Java\n\nA. Author"]), Match::Sure(3));
    assert_eq!(run(&["Automated detection of tuberculosis\nwith deep learning: a systematic review\n\nB. Author"]), Match::Sure(2), "the longer title wins");
}

#[test]
fn a_doi_counts_only_as_a_whole_and_together_with_the_title() {
    let title = "Tuberculosis detection, automated with deep learning";
    assert_eq!(run(&[&format!("{title}\n\nhttps://doi.org/10.1234/tb.1\n")]), Match::Sure(1));
    assert_eq!(run(&[&format!("{title}\n\nhttps://doi.org/10.1234/\ntb.1\n")]), Match::Sure(1), "broken over two lines");
    assert_eq!(run(&["Another study of lungs\n\ndoi 10.1234/tb.12."]), Match::Unsure(vec![2]), "cited, or a cover page");
    assert_eq!(run(&["Another study of lungs\n\n10.1234/tb.1.s001 and 10.1234/tb.123"]), Match::Unsure(vec![]));
    assert_eq!(run(&["Deep learning\n\ndoi:10.1234/short"]), Match::Unsure(vec![4]), "a two-word title proves little");
}

#[test]
fn a_text_about_an_article_is_not_that_article() {
    assert_eq!(run(&[&format!("Correction: {TB}\n\nhttps://doi.org/10.1234/tb.1")]), Match::Unsure(vec![1, 2]));
    let editorial = format!("Machines that read films\n\nAn editorial. {}\n\nReferences\n\n1. Doe J. {TB}. doi:10.1234/tb.1", "The debate goes on. ".repeat(150));
    assert_eq!(run(&[&editorial]), Match::Unsure(vec![1]));
}

#[test]
fn the_same_title_twice_is_settled_by_the_doi_or_left_to_the_researcher() {
    let mut list = library();
    list.push(known(5, "10.5555/preprint", TB));
    let ask = |text: &str| find(&[text.to_string()], &list);
    assert_eq!(ask(&format!("{TB}\n\ndoi: 10.5555/preprint")), Match::Sure(5));
    assert_eq!(ask(&format!("{TB}\n\nA. Author")), Match::Unsure(vec![1, 5, 2]));
}

/// Page texts read from real PDFs against real titles. Run with: CELAH_PAGES=file.json cargo test real_match -- --ignored --nocapture
#[test]
#[ignore]
fn real_match() {
    let list = [
        known(1, "10.1371/journal.pone.0221339", "A systematic review of the diagnostic accuracy of artificial intelligence-based computer programs to analyze chest x-rays for pulmonary tuberculosis"),
        known(2, "10.1371/journal.pmed.1002686", "Deep learning for chest radiograph diagnosis: A retrospective comparison of the CheXNeXt algorithm to practicing radiologists"),
        known(3, "", "CheXNet: Radiologist-Level Pneumonia Detection on Chest X-Rays with Deep Learning"),
        known(4, "10.18653/v1/n19-1423", "BERT: Pre-training of Deep Bidirectional Transformers for Language Understanding"),
        known(5, "10.1148/radiol.2017162326", "Deep Learning at Chest Radiography: Automated Classification of Pulmonary Tuberculosis by Using Convolutional Neural Networks"),
    ];
    for path in std::env::var("CELAH_PAGES").unwrap().split(',') {
        let doc: Vec<String> = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        println!("{path}: {:?}", find(&doc, &list));
        let without: Vec<Known> = list.iter().filter(|k| find(&doc, &list) != Match::Sure(k.id)).map(|k| known(k.id, k.doi.as_deref().unwrap_or(""), &k.title)).collect();
        println!("   without it: {:?}", find(&doc, &without));
    }
}
