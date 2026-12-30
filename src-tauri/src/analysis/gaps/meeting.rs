//! How often two topics already meet. A gap that names two topics must name ones the
//! collection rarely combines, whatever the theme or cluster around them looks like.

use super::ctx::share_word;
use super::model::Signal;
use super::Ctx;
use crate::tr;

/// Topics that meet at most this share of what their frequencies predict count as apart.
const MAX_RATIO: f64 = 0.5;
/// Below this expected count, never meeting may be chance.
const JUDGED: f64 = 3.0;

/// Documents with both keywords, and the number expected from their frequencies.
/// None when either label is not among the collection's top keywords.
fn meeting(ctx: &Ctx, a: &str, b: &str) -> Option<(i64, f64)> {
    let net = &ctx.net;
    let find = |label: &str| net.labels.iter().position(|l| l.eq_ignore_ascii_case(label));
    let (i, j) = (find(a)?, find(b)?);
    let observed = net.pairs.get(&(i.min(j), i.max(j))).copied().unwrap_or(0);
    Some((observed, (net.freq[i] * net.freq[j]) as f64 / net.years.len() as f64))
}

/// The most prominent topic of each side (both listed best first) that rarely meet, taking
/// pairs frequent enough to judge before others. None when every pair meets.
pub fn apart<'a>(ctx: &Ctx, left: &[&'a str], right: &[&'a str]) -> Option<(&'a str, &'a str)> {
    let mut pairs: Vec<(bool, usize, &str, &str)> = Vec::new();
    for (x, &a) in left.iter().enumerate() {
        for (y, &b) in right.iter().enumerate() {
            if a.eq_ignore_ascii_case(b) || share_word(a, b) {
                continue;
            }
            match meeting(ctx, a, b) {
                Some((observed, expected)) if observed as f64 > MAX_RATIO * expected => {}
                known => pairs.push((known.is_none_or(|(_, e)| e < JUDGED), x + y, a, b)),
            }
        }
    }
    pairs.into_iter().min_by_key(|p| (p.0, p.1)).map(|p| (p.2, p.3))
}

/// The counts behind the pair, shown with the gap's other signals.
pub fn signal(ctx: &Ctx, a: &str, b: &str) -> Option<Signal> {
    let (observed, expected) = meeting(ctx, a, b)?;
    Some(Signal {
        analysis: tr!("Ko-kemunculan kata kunci", "Keyword co-occurrence"),
        finding: tr!(
            format!("{a} dengan {b}: {observed} dokumen, perkiraan {expected:.1}"),
            format!("{a} with {b}: {observed} documents, expected {expected:.1}")
        ),
        screen: "conceptual",
        tab: None,
    })
}

#[cfg(test)]
mod tests {
    use super::{apart, signal, Ctx};
    use crate::analysis::cooccur::{self, Field};
    use crate::db::{insert::insert_many, open_memory, papers::NewPaper};

    fn ctx(groups: &[(usize, &str)]) -> Ctx {
        let mut conn = open_memory();
        let mut papers = Vec::new();
        for (n, keywords) in groups {
            for _ in 0..*n {
                let id = papers.len();
                papers.push(NewPaper { ext_id: format!("p{id}"), title: format!("Paper {id}"), year: Some(2020), keywords: Some((*keywords).into()), ..Default::default() });
            }
        }
        insert_many(&mut conn, &papers, "Test").unwrap();
        Ctx::new(cooccur::build(&conn, Field::AuthorKeywords, 250).unwrap(), 2021, Default::default())
    }

    #[test]
    fn names_topics_that_rarely_meet_and_skips_those_that_do() {
        // "robot" meets "sensor" often, never "vaccine" (expected 4), never "opera" (expected 0.4).
        let c = ctx(&[(10, "robot; sensor"), (20, "vaccine; clinic"), (2, "opera"), (18, "clinic")]);
        assert_eq!(apart(&c, &["robot"], &["sensor", "opera", "vaccine"]), Some(("robot", "vaccine")), "a judged pair comes before a prominent guess");
        assert_eq!(apart(&c, &["robot"], &["sensor", "opera"]), Some(("robot", "opera")));
        assert_eq!(apart(&c, &["robot"], &["sensor"]), None, "topics that meet are no gap");
        assert_eq!(apart(&c, &["robot"], &["Robot", "robot arms"]), None, "nor are variants of one topic");
        assert_eq!(apart(&c, &["robot"], &["not in the collection"]), Some(("robot", "not in the collection")), "unknown is not refused");
        assert!(signal(&c, "robot", "vaccine").unwrap().finding.contains("0 dokumen, perkiraan 4.0"));
        assert!(signal(&c, "robot", "not in the collection").is_none());
    }
}
