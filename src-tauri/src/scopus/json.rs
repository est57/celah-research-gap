//! Loose readers for Elsevier JSON, which is converted from XML: a list with one item
//! arrives as an object, and a value may be a string, a number or {"$": "..."}.

use serde_json::Value;

/// The items of a list that may also be a single object.
pub fn many(v: &Value) -> Vec<&Value> {
    match v {
        Value::Array(a) => a.iter().collect(),
        Value::Object(_) => vec![v],
        _ => Vec::new(),
    }
}

/// Trimmed, non-empty text of a string, number or {"$": ...} value.
pub fn text(v: &Value) -> Option<String> {
    let s = match v {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        Value::Object(o) => return o.get("$").and_then(text),
        _ => return None,
    };
    (!s.is_empty()).then_some(s)
}

pub fn number(v: &Value) -> Option<f64> {
    text(v)?.parse().ok().filter(|n: &f64| n.is_finite())
}
