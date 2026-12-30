//! What a name, a term and a list of categories may contain.

use super::{invalid, Value, MAX_NAME, MAX_TERMS, MAX_VALUES};
use crate::error::AppResult;

/// Trimmed text of 1 to `MAX_NAME` printable characters with something to match in it.
pub(super) fn clean(raw: &str) -> AppResult<String> {
    let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() > MAX_NAME || text.chars().any(char::is_control) || !text.chars().any(char::is_alphanumeric) {
        return invalid(crate::tr!(format!("nama dan istilah berisi 1 sampai {MAX_NAME} karakter"), format!("names and terms are 1 to {MAX_NAME} characters")));
    }
    Ok(text)
}

pub(super) fn checked(kind: &str, values: &[Value]) -> AppResult<Vec<Value>> {
    if !(2..=MAX_VALUES).contains(&values.len()) {
        return invalid(crate::tr!(format!("sebuah aspek berisi 2 sampai {MAX_VALUES} kategori"), format!("an aspect has 2 to {MAX_VALUES} categories")));
    }
    let mut out: Vec<Value> = Vec::new();
    for v in values {
        let name = clean(&v.name)?;
        if out.iter().any(|o| o.name.to_lowercase() == name.to_lowercase()) {
            return invalid(crate::tr!(format!("kategori \"{name}\" ditulis dua kali"), format!("the category \"{name}\" is listed twice")));
        }
        let (code, terms) = if kind == "country" {
            let code = v.code.as_deref().and_then(crate::geo::normalize_code).or_else(|| crate::analysis::evidence_map::code_of(&name).map(Into::into));
            if code.is_none() {
                return invalid(crate::tr!(format!("negara \"{name}\" tidak dikenal"), format!("the country \"{name}\" is not known")));
            }
            (code, Vec::new())
        } else {
            let terms = v.terms.iter().filter(|t| !t.trim().is_empty()).map(|t| clean(t)).collect::<AppResult<Vec<_>>>()?;
            if terms.is_empty() || terms.len() > MAX_TERMS {
                return invalid(crate::tr!(format!("kategori \"{name}\" memerlukan 1 sampai {MAX_TERMS} istilah"), format!("the category \"{name}\" needs 1 to {MAX_TERMS} terms")));
            }
            (None, terms)
        };
        out.push(Value { id: v.id, name, code, terms });
    }
    Ok(out)
}
