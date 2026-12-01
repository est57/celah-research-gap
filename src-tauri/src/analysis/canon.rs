//! Merges keyword variants before any keyword analysis, without the researcher's help:
//! spelling and plural forms ("Neural Networks", "neural-network") and acronyms with
//! their expansions ("CNN", "convolutional neural networks"). Acronyms are resolved from
//! keywords whose initials match, or from definitions in abstracts ("... network (CNN)").
//! Synonyms the researcher set by hand are applied earlier and always win.

use crate::db::synonyms::suggest::{acronym, initials, spelling_form, STOP};
use crate::error::AppResult;
use rusqlite::Connection;
use std::collections::HashMap;

pub type DocTerms = Vec<Vec<(String, String)>>;

/// "... convolutional neural networks (CNNs) ..." -> ("cnn", "convolutional neural network").
fn definitions(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('(') {
        let Some(close) = rest[open..].find(')').map(|c| open + c) else { break };
        let inner = rest[open + 1..close].trim();
        if let Some(acr) = acronym(inner) {
            let words: Vec<&str> = rest[..open].split_whitespace().rev().take(acr.len() + 3).collect();
            // Shortest run of preceding words whose initials spell the acronym.
            for n in 2..=words.len() {
                let phrase: Vec<&str> = words[..n].iter().rev().copied().collect();
                let form = spelling_form(&phrase.join(" "));
                if initials(&form).as_deref() == Some(acr.as_str()) && !STOP.contains(&phrase[0].to_lowercase().as_str()) {
                    out.push((acr.clone(), form));
                    break;
                }
            }
        }
        rest = &rest[close + 1..];
    }
    out
}

/// Most frequent expansion of each acronym defined in the abstracts.
fn defined(conn: &Connection) -> AppResult<HashMap<String, String>> {
    let mut stmt = conn.prepare("SELECT abstract FROM papers WHERE abstract LIKE '%(%'")?;
    let mut votes: HashMap<String, HashMap<String, usize>> = HashMap::new();
    for text in stmt.query_map([], |r| r.get::<_, String>(0))? {
        for (acr, form) in definitions(&text?) {
            *votes.entry(acr).or_default().entry(form).or_default() += 1;
        }
    }
    Ok(votes.into_iter().filter_map(|(a, v)| v.into_iter().max_by(|x, y| x.1.cmp(&y.1).then(y.0.cmp(&x.0))).map(|(f, _)| (a, f))).collect())
}

/// Rewrites every document's terms to merged keys and one shared label per concept.
pub fn merge(conn: &Connection, docs: DocTerms) -> AppResult<DocTerms> {
    let mut freq: HashMap<String, usize> = HashMap::new();
    let mut labels: HashMap<String, HashMap<String, usize>> = HashMap::new();
    let mut acronyms: HashMap<String, String> = HashMap::new();
    for (_, label) in docs.iter().flatten() {
        let form = spelling_form(label);
        *freq.entry(form.clone()).or_default() += 1;
        *labels.entry(form.clone()).or_default().entry(label.clone()).or_default() += 1;
        if let Some(a) = acronym(label) {
            acronyms.insert(form, a);
        }
    }
    // Acronym form -> expansion form: a keyword with matching initials first, else the abstracts.
    let mut by_initials: HashMap<String, (&String, usize)> = HashMap::new();
    for (form, &n) in &freq {
        if let Some(i) = initials(form) {
            let slot = by_initials.entry(i).or_insert((form, n));
            // Ties go to the alphabetically first form, so the choice is the same every run.
            if n > slot.1 || (n == slot.1 && form < slot.0) { *slot = (form, n); }
        }
    }
    let defs = defined(conn)?;
    let mut target: HashMap<String, String> = HashMap::new();
    for form in freq.keys() {
        // A term written in capitals is an acronym; a lowercase word (title terms) counts
        // only when an abstract defines it, so "image" never turns into five words.
        let expansion = match acronyms.get(form) {
            Some(acr) => by_initials.get(acr).map(|(exp, _)| (*exp).clone()).or_else(|| defs.get(acr).cloned()),
            None => defs.get(form).cloned(),
        };
        if let Some(exp) = expansion.filter(|e| e != form) {
            target.insert(form.clone(), exp);
        }
    }
    let label_of = |form: &String| -> String {
        labels.get(form).and_then(|v| v.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.len().cmp(&a.0.len())).then(b.0.cmp(a.0))).map(|(l, _)| l.clone())).unwrap_or_else(|| form.clone())
    };
    let shown: HashMap<String, String> = freq.keys().chain(target.values()).map(|f| (f.clone(), label_of(f))).collect();
    Ok(docs
        .into_iter()
        .map(|terms| {
            let mut out: Vec<(String, String)> = Vec::new();
            for (_, label) in terms {
                let form = spelling_form(&label);
                let key = target.get(&form).cloned().unwrap_or(form);
                if !out.iter().any(|(k, _)| *k == key) {
                    let shown = shown.get(&key).cloned().unwrap_or_else(|| key.clone());
                    out.push((key, shown));
                }
            }
            out
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{insert::insert_many, open_memory, papers::NewPaper};

    #[test]
    fn reads_acronym_definitions_from_text() {
        let d = definitions("We train convolutional neural networks (CNNs) and a support vector machine (SVM) here (n = 30).");
        assert_eq!(d, vec![("cnn".into(), "convolutional neural network".into()), ("svm".into(), "support vector machine".into())]);
    }

    #[test]
    fn merges_spelling_variants_and_acronyms() {
        let mut conn = open_memory();
        let p = NewPaper { ext_id: "a".into(), title: "x".into(), abstract_text: Some("A long short-term memory (LSTM) model.".into()), ..Default::default() };
        insert_many(&mut conn, &[p], "Test").unwrap();
        let t = |l: &str| (l.to_lowercase(), l.to_string());
        let docs = vec![
            vec![t("CNN"), t("Neural Networks")],
            vec![t("convolutional neural network"), t("neural network"), t("lstm")],
            vec![t("Convolutional Neural Networks"), t("CNNs")],
        ];
        let out = merge(&conn, docs).unwrap();
        assert_eq!(out[0][0].0, "convolutional neural network", "{out:?}");
        assert_eq!(out[0][1].0, out[1][1].0, "plural folds");
        assert_eq!(out[1][2].0, "long short term memory", "defined in an abstract");
        assert_eq!(out[2].len(), 1, "CNNs and its expansion are one term in a document");
    }
}
