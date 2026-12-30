//! How easily a cell this empty comes about when its row and column have nothing to do
//! with each other (hypergeometric lower tail, the one-sided Fisher exact test).

/// ln(0!) to ln(n!).
pub fn ln_factorials(n: usize) -> Vec<f64> {
    let mut out = vec![0.0; n + 1];
    for i in 1..=n {
        out[i] = out[i - 1] + (i as f64).ln();
    }
    out
}

/// Probability of at most `observed` shared documents, out of `ln.len() - 1` documents of
/// which `row` are in the row and `col` in the column.
pub fn at_most(ln: &[f64], row: usize, col: usize, observed: usize) -> f64 {
    let n = ln.len() - 1;
    let choose = |a: usize, b: usize| ln[a] - ln[b] - ln[a - b];
    // Fewer than this cannot be shared: the two are too large to avoid each other.
    let least = (row + col).saturating_sub(n);
    let sum: f64 = (least..=observed.min(row).min(col)).map(|k| (choose(row, k) + choose(n - row, col - k) - choose(n, col)).exp()).sum();
    sum.min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_known_probabilities() {
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} is not {b}");
        // Fisher's tea tasting: 8 cups, 4 of each; no cup right is 1 in 70, at most one 17 in 70.
        let ln = ln_factorials(8);
        near(at_most(&ln, 4, 4, 0), 1.0 / 70.0);
        near(at_most(&ln, 4, 4, 1), 17.0 / 70.0);
        near(at_most(&ln, 4, 4, 4), 1.0);
        // 6 and 5 of 8 share at least 3.
        near(at_most(&ln, 6, 5, 2), 0.0);
        near(at_most(&ln, 0, 5, 0), 1.0);
        // A large collection neither overflows nor vanishes.
        let ln = ln_factorials(20_000);
        assert!((0.0..1e-6).contains(&at_most(&ln, 2_000, 1_000, 50)) && at_most(&ln, 2_000, 1_000, 100) > 0.4);
    }
}
