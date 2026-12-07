//! Research problem, objectives and questions under each gap of the report, in the
//! report's language (reports run inside `lang::with_english`).

use crate::analysis::gaps::framing::Framing;
use crate::tr;

/// (problem, objectives, questions) headings.
pub fn labels() -> (&'static str, &'static str, &'static str) {
    (
        tr!("Masalah penelitian", "Research problem"),
        tr!("Tujuan penelitian", "Research objectives"),
        tr!("Pertanyaan penelitian", "Research questions"),
    )
}

/// "RO1. ..." and "RQ1. ..." lines.
pub fn numbered(f: &Framing) -> (Vec<String>, Vec<String>) {
    let ro = f.objectives.iter().enumerate().map(|(i, o)| format!("RO{}. {o}", i + 1)).collect();
    let rq = f.questions.iter().enumerate().map(|(i, q)| format!("RQ{}. {q}", i + 1)).collect();
    (ro, rq)
}

/// The block as Markdown, appended after the gap's paragraph.
pub fn markdown(f: &Framing) -> String {
    let (problem, objectives, questions) = labels();
    let (ro, rq) = numbered(f);
    let list = |items: Vec<String>| items.iter().map(|x| format!("- {x}\n")).collect::<String>();
    // Questions come before objectives, as in a thesis proposal: each objective answers a question.
    format!("**{problem}.** {}\n\n**{questions}**\n\n{}\n**{objectives}**\n\n{}\n", f.problem, list(rq), list(ro))
}
