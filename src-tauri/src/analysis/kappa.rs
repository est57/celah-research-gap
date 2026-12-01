//! Cohen's kappa for two raters on two categories (include / exclude), with the
//! Landis and Koch reading of its strength.

use serde::Serialize;

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Agreement {
    /// [[both include, AI include / human exclude], [AI exclude / human include, both exclude]]
    pub table: [[u32; 2]; 2],
    pub n: u32,
    pub observed: f64,
    pub expected: f64,
    pub kappa: f64,
    /// "poor", "slight", "fair", "moderate", "substantial" or "almost perfect".
    pub strength: &'static str,
}

/// `pairs` are (AI says include, human says include).
pub fn cohen(pairs: &[(bool, bool)]) -> Option<Agreement> {
    if pairs.is_empty() {
        return None;
    }
    let mut table = [[0u32; 2]; 2];
    for &(ai, human) in pairs {
        table[usize::from(!ai)][usize::from(!human)] += 1;
    }
    let n = pairs.len() as f64;
    let observed = (table[0][0] + table[1][1]) as f64 / n;
    let ai_inc = (table[0][0] + table[0][1]) as f64 / n;
    let hu_inc = (table[0][0] + table[1][0]) as f64 / n;
    let expected = ai_inc * hu_inc + (1.0 - ai_inc) * (1.0 - hu_inc);
    let kappa = if (1.0 - expected).abs() < 1e-12 { 1.0 } else { (observed - expected) / (1.0 - expected) };
    let strength = match kappa {
        k if k < 0.0 => "poor",
        k if k <= 0.20 => "slight",
        k if k <= 0.40 => "fair",
        k if k <= 0.60 => "moderate",
        k if k <= 0.80 => "substantial",
        _ => "almost perfect",
    };
    Some(Agreement { table, n: pairs.len() as u32, observed, expected, kappa, strength })
}

#[cfg(test)]
mod tests {
    #[test]
    fn matches_a_worked_example() {
        // 20 both include, 5 AI include only, 10 human include only, 15 both exclude.
        let mut pairs = vec![(true, true); 20];
        pairs.extend(vec![(true, false); 5]);
        pairs.extend(vec![(false, true); 10]);
        pairs.extend(vec![(false, false); 15]);
        let a = super::cohen(&pairs).unwrap();
        assert_eq!(a.table, [[20, 5], [10, 15]]);
        assert!((a.observed - 0.7).abs() < 1e-9 && (a.expected - 0.5).abs() < 1e-9 && (a.kappa - 0.4).abs() < 1e-9);
        assert_eq!(a.strength, "fair");
        assert!(super::cohen(&[]).is_none());
    }
}
