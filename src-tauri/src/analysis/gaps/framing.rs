//! Research framing for a gap: a research problem, five research objectives and five research
//! questions that all start with "How" (Bagaimana), built from the gap's kind and its two terms.

use super::model::Kind;
use crate::tr;
use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
pub struct Framing {
    pub problem: String,
    pub objectives: Vec<String>,
    pub questions: Vec<String>,
}

/// `a` is the gap's first term; `b` the second, or the main themes when there is none.
pub fn frame(kind: Kind, a: &str, b: Option<&str>) -> Framing {
    let main = tr!("tema-tema utama", "the main themes");
    let b = b.unwrap_or(main);
    if kind == Kind::Explicit {
        return single(a);
    }
    let problem = match kind {
        Kind::Structural => tr!(
            format!("Kelompok penelitian {a} dan {b} berkembang terpisah dan jarang saling merujuk, sehingga metode dan temuan dari satu kelompok belum dimanfaatkan oleh kelompok lainnya."),
            format!("The {a} and {b} research clusters grow apart and rarely cite each other, so methods and findings of one cluster are not yet used by the other.")
        ),
        Kind::Front => tr!(
            format!("Front riset {a} berdampak tinggi tetapi jarang berbagi rujukan dengan front {b}, sehingga kedua aliran penelitian belum saling memperkaya."),
            format!("The {a} research front has high impact but shares few references with the {b} front, so the two streams do not yet inform each other.")
        ),
        Kind::Emerging => tr!(
            format!("Tema {a} sedang tumbuh cepat tetapi belum terhubung dengan {b}, sehingga kontribusinya terhadap arus utama penelitian belum jelas."),
            format!("The {a} theme is growing fast but is not yet linked to {b}, so its contribution to mainstream research is unclear.")
        ),
        Kind::Niche => tr!(
            format!("Tema {a} sudah matang di dalam kelompoknya sendiri tetapi jarang dikaitkan dengan {b}, sehingga temuannya belum dimanfaatkan secara luas."),
            format!("The {a} theme is mature within its own cluster but rarely linked to {b}, so its findings are not yet widely used.")
        ),
        Kind::Evidence => tr!(
            format!("Kekuatan bukti tentang gabungan \"{a}\" dan \"{b}\" belum dapat dipastikan dari literatur yang dikaji."),
            format!("The strength of the evidence on combining \"{a}\" and \"{b}\" cannot yet be established from the literature reviewed.")
        ),
        _ => tr!(
            format!("{a} dan {b} sama-sama banyak diteliti, tetapi jarang diteliti bersama, sehingga belum diketahui bagaimana keduanya dapat saling melengkapi."),
            format!("{a} and {b} are both widely studied but rarely together, so it is not yet known how they can complement each other.")
        ),
    };
    Framing {
        problem,
        objectives: vec![
            tr!(format!("Menganalisis penerapan pendekatan, metode, atau temuan dari {a} pada {b}."), format!("To analyse how approaches, methods or findings from {a} apply to {b}.")),
            tr!(format!("Mengevaluasi perubahan kinerja atau hasil pada {b} ketika {a} digunakan, dibandingkan pendekatan yang sudah ada."), format!("To evaluate how performance or outcomes in {b} change when {a} is used, compared with existing approaches.")),
            tr!(format!("Mengidentifikasi faktor konteks (data, populasi, atau lingkungan penerapan) yang memengaruhi keberhasilan penggabungan {a} dan {b}."), format!("To identify the context factors (data, population or setting) that affect combining {a} and {b}.")),
            tr!(format!("Merumuskan kerangka atau desain studi untuk meneliti {a} dan {b} secara bersamaan."), format!("To design a framework or study design that examines {a} and {b} together.")),
            tr!(format!("Memvalidasi hasil penggabungan {a} dan {b} serta menilai kemungkinan penerapannya pada penelitian dan praktik lain."), format!("To validate the results of combining {a} and {b} and assess how they generalise to other research and practice.")),
        ],
        questions: vec![
            tr!(format!("Bagaimana pendekatan, metode, atau temuan dari {a} dapat diterapkan pada {b}?"), format!("How can approaches, methods or findings from {a} be applied to {b}?")),
            tr!(format!("Bagaimana kinerja atau hasil pada {b} berubah ketika {a} digunakan, dibandingkan pendekatan yang sudah ada?"), format!("How do performance or outcomes in {b} change when {a} is used, compared with existing approaches?")),
            tr!(format!("Bagaimana faktor konteks (data, populasi, atau lingkungan penerapan) memengaruhi keberhasilan penggabungan {a} dan {b}?"), format!("How do context factors (data, population or setting) affect the success of combining {a} and {b}?")),
            tr!(format!("Bagaimana kerangka atau desain studi yang tepat untuk meneliti {a} dan {b} secara bersamaan?"), format!("How should a framework or study design be built to examine {a} and {b} together?")),
            tr!(format!("Bagaimana hasil penggabungan {a} dan {b} dapat divalidasi dan diterapkan pada penelitian serta praktik lain?"), format!("How can the results of combining {a} and {b} be validated and applied to other research and practice?")),
        ],
    }
}

/// Gaps the authors state themselves, around one keyword.
fn single(a: &str) -> Framing {
    Framing {
        problem: tr!(
            format!("Sejumlah studi tentang {a} menyatakan masih ada pertanyaan terbuka dan perlunya penelitian lanjutan, tetapi persoalan tersebut belum dijawab secara langsung."),
            format!("Several studies on {a} state that open questions remain and further research is needed, but these issues have not been addressed directly.")
        ),
        objectives: vec![
            tr!(format!("Merumuskan secara operasional persoalan {a} yang disebut belum terjawab."), format!("To state operationally the open issues on {a}.")),
            tr!(format!("Mengembangkan pendekatan atau metode yang menjawab keterbatasan studi {a} sebelumnya."), format!("To develop an approach or method that addresses the limitations of earlier {a} studies.")),
            tr!(format!("Membandingkan hasil yang diperoleh dengan temuan studi {a} sebelumnya."), format!("To compare the results with the findings of earlier {a} studies.")),
            tr!(format!("Mengidentifikasi faktor konteks yang memengaruhi hasil penelitian {a}."), format!("To identify the context factors that affect {a} results.")),
            tr!(format!("Memvalidasi temuan baru tentang {a} dan menilai penerapannya dalam praktik."), format!("To validate new findings on {a} and assess their use in practice.")),
        ],
        questions: vec![
            tr!(format!("Bagaimana persoalan yang disebut belum terjawab dalam studi tentang {a} dapat dirumuskan secara operasional?"), format!("How can the open issues reported in {a} studies be stated operationally?")),
            tr!(format!("Bagaimana pendekatan atau metode baru dapat menjawab keterbatasan studi {a} sebelumnya?"), format!("How can a new approach or method address the limitations of earlier {a} studies?")),
            tr!(format!("Bagaimana hasil yang diperoleh dibandingkan dengan temuan studi {a} sebelumnya?"), format!("How do the results compare with the findings of earlier {a} studies?")),
            tr!(format!("Bagaimana faktor konteks (data, populasi, atau lingkungan penerapan) memengaruhi hasil penelitian {a}?"), format!("How do context factors (data, population or setting) affect {a} results?")),
            tr!(format!("Bagaimana temuan baru tentang {a} dapat divalidasi dan diterapkan dalam praktik?"), format!("How can new findings on {a} be validated and applied in practice?")),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::{frame, Kind};

    #[test]
    fn every_kind_gets_five_how_questions_and_five_objectives() {
        for kind in [Kind::Matrix, Kind::Emerging, Kind::Niche, Kind::Structural, Kind::Explicit, Kind::Idea, Kind::Front, Kind::Evidence] {
            let f = frame(kind, "transformer", Some("cough sound"));
            assert_eq!((f.questions.len(), f.objectives.len()), (5, 5));
            assert!(f.questions.iter().all(|q| q.starts_with("Bagaimana") && q.ends_with('?')), "{kind:?}");
            assert!(f.problem.contains("transformer"));
        }
        assert!(frame(Kind::Emerging, "federated learning", None).problem.contains("tema-tema utama"));
        let en = crate::lang::with_english(true, || frame(Kind::Matrix, "a", Some("b")));
        assert!(en.questions.iter().all(|q| q.starts_with("How")));
    }
}
