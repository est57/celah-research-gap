//! Cosine bisecting k-means for semantic topics: deterministic, and without the single-
//! document topics that outliers produce in plain k-means.

const ITERATIONS: usize = 25;

pub(super) fn normalized(mut v: Vec<f32>) -> Vec<f32> {
    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
    v.iter_mut().for_each(|x| *x /= n);
    v
}

pub(super) fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn centroid(vs: &[Vec<f32>], members: &[usize]) -> Vec<f32> {
    let mut sum = vec![0.0f32; vs[0].len()];
    for &i in members {
        sum.iter_mut().zip(&vs[i]).for_each(|(s, x)| *s += x);
    }
    normalized(sum)
}

/// Splits `members` in two with cosine 2-means, seeded with the document farthest from
/// the centroid and the one farthest from that, so the result is the same on every run.
fn split(vs: &[Vec<f32>], members: &[usize]) -> (Vec<usize>, Vec<usize>) {
    let c = centroid(vs, members);
    let far = |from: &[f32]| *members.iter().min_by(|&&a, &&b| dot(&vs[a], from).total_cmp(&dot(&vs[b], from))).unwrap_or(&members[0]);
    let a0 = far(&c);
    let b0 = far(&vs[a0]);
    let (mut ca, mut cb) = (vs[a0].clone(), vs[b0].clone());
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for _ in 0..ITERATIONS {
        let (l, r): (Vec<usize>, Vec<usize>) = members.iter().partition(|&&i| dot(&vs[i], &ca) >= dot(&vs[i], &cb));
        let done = l == left;
        (left, right) = (l, r);
        if left.is_empty() || right.is_empty() || done { break; }
        (ca, cb) = (centroid(vs, &left), centroid(vs, &right));
    }
    (left, right)
}

/// Bisecting k-means: the largest topic is split until there are `k`, which keeps topics
/// of comparable size instead of one giant topic and many single documents. Topics
/// smaller than `min` are then folded into the nearest larger one.
pub fn kmeans(vs: &[Vec<f32>], k: usize) -> Vec<usize> {
    let min = (vs.len() / 40).max(3);
    let mut groups: Vec<Vec<usize>> = vec![(0..vs.len()).collect()];
    let mut stuck: Vec<bool> = vec![false];
    while groups.len() < k {
        let Some(big) = (0..groups.len()).filter(|&g| !stuck[g] && groups[g].len() >= 2 * min).max_by_key(|&g| groups[g].len()) else { break };
        let (l, r) = split(vs, &groups[big]);
        if l.len() < min || r.len() < min {
            // An outlier split off; keep this topic whole and split the next largest instead.
            stuck[big] = true;
            continue;
        }
        groups[big] = l;
        groups.push(r);
        stuck.push(false);
    }
    let centers: Vec<Vec<f32>> = groups.iter().map(|g| centroid(vs, g)).collect();
    let mut label = vec![0; vs.len()];
    for (g, members) in groups.iter().enumerate() {
        members.iter().for_each(|&i| label[i] = g);
    }
    let big: Vec<usize> = (0..groups.len()).filter(|&g| groups[g].len() >= min).collect();
    for (i, l) in label.iter_mut().enumerate() {
        if groups[*l].len() < min && !big.is_empty() {
            *l = *big.iter().max_by(|&&a, &&b| dot(&vs[i], &centers[a]).total_cmp(&dot(&vs[i], &centers[b]))).unwrap_or(&big[0]);
        }
    }
    label
}
