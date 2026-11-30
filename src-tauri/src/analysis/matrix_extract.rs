//! First draft of a literature-matrix row from an abstract: each sentence goes to the
//! column whose cue words it matches best. Structured abstracts ("Methods:") win outright.
//! The researcher corrects the draft; this only saves typing.

/// Column ids, in table order.
pub const COLUMNS: [&str; 5] = ["aim", "method", "data", "result", "limitation"];

const CUES: [&[&str]; 5] = [
    &["aim", "objective", "purpose", "this study", "this paper", "we investigate", "we propose", "to investigate", "to evaluate", "to assess", "to develop", "goal"],
    &["method", "approach", "using", "we used", "model", "algorithm", "framework", "trained", "architecture", "technique", "design", "analysis was", "were analyzed"],
    &["dataset", "data", "participants", "patients", "samples", "subjects", "collected", "recordings", "images", "cohort", "respondents", "records"],
    &["result", "accuracy", "achieved", "outperform", "showed", "shows", "found", "improve", "f1", "auc", "sensitivity", "precision", "%"],
    &["limitation", "however", "future work", "future research", "further research", "remains", "lack", "limited", "unclear", "challenge"],
];

/// Headings of structured abstracts, per column.
const HEADINGS: [&[&str]; 5] = [
    &["background", "objective", "objectives", "aim", "aims", "purpose", "introduction"],
    &["method", "methods", "methodology", "design", "approach"],
    &["data", "dataset", "participants", "setting", "materials"],
    &["result", "results", "findings", "conclusion", "conclusions"],
    &["limitation", "limitations"],
];

const MAX_CELL: usize = 600;

fn sentences(text: &str) -> Vec<&str> {
    text.split_inclusive(['.', '?', '!']).map(str::trim).filter(|s| s.len() > 20).collect()
}

/// A structured-abstract heading at the start of the sentence, as a column index.
fn heading(sentence: &str) -> Option<usize> {
    let (head, _) = sentence.split_once(':')?;
    let head = head.trim().to_lowercase();
    if head.split_whitespace().count() > 3 { return None; }
    HEADINGS.iter().position(|hs| hs.iter().any(|h| head.ends_with(h)))
}

fn best(sentence: &str) -> Option<usize> {
    let low = sentence.to_lowercase();
    let scores: Vec<usize> = CUES.iter().map(|cues| cues.iter().filter(|c| low.contains(*c)).count()).collect();
    let max = *scores.iter().max()?;
    // On a tie the later column wins: a sentence with "however" is a limitation first.
    (max > 0).then(|| scores.iter().rposition(|&s| s == max).unwrap_or(0))
}

/// One draft cell per column; empty when nothing in the abstract fits.
pub fn extract(abstract_text: &str) -> [String; 5] {
    let mut out: [String; 5] = Default::default();
    let mut section: Option<usize> = None;
    for s in sentences(abstract_text) {
        if let Some(h) = heading(s) { section = Some(h); }
        let Some(col) = section.or_else(|| best(s)) else { continue };
        if out[col].chars().count() + s.chars().count() <= MAX_CELL {
            if !out[col].is_empty() { out[col].push(' '); }
            out[col].push_str(s);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_sentences_into_columns() {
        let a = "This study aims to detect tuberculosis from cough sounds. We trained a convolutional model on spectrograms. \
                 Recordings from 300 patients were collected in two clinics. The model achieved 91% accuracy. \
                 However, the small cohort limits generalization.";
        let row = extract(a);
        assert!(row[0].contains("aims"), "{row:?}");
        assert!(row[1].contains("convolutional"));
        assert!(row[2].contains("300 patients"));
        assert!(row[3].contains("91%"));
        assert!(row[4].contains("However"));
    }

    #[test]
    fn follows_structured_headings() {
        let row = extract("Objective: to compare two screening tools here. Methods: a randomized trial in five districts was run. Results: both tools were similar overall.");
        assert!(row[0].starts_with("Objective"));
        assert!(row[1].starts_with("Methods"));
        assert!(row[3].starts_with("Results"));
    }
}
