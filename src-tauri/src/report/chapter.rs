//! Chapter 2 as Word: the saved literature-review drafts per topic, one reference list,
//! and the literature matrix as a landscape appendix table.

use super::docx::{esc, package, para};
use crate::error::AppResult;

pub struct MatrixLine {
    /// "Rahman et al. (2024). Title"
    pub document: String,
    pub cells: [String; 5],
}

pub struct Chapter<'a> {
    pub title: &'a str,
    pub lead: &'a str,
    /// (section title, paragraphs)
    pub sections: Vec<(String, Vec<String>)>,
    pub refs_title: &'a str,
    pub references: Vec<String>,
    pub matrix_title: &'a str,
    pub columns: [&'a str; 7],
    pub matrix: Vec<MatrixLine>,
}

const MARGIN: &str = r#"<w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="708" w:footer="708" w:gutter="0"/>"#;
/// Landscape A4 text width is 13,958 twips: number, document, then five equal columns.
const WIDTHS: [u32; 7] = [500, 3000, 2091, 2091, 2092, 2092, 2092];

fn cell(text: &str, width: u32, bold: bool) -> String {
    let b = if bold { "<w:b/>" } else { "" };
    format!(
        r#"<w:tc><w:tcPr><w:tcW w:w="{width}" w:type="dxa"/></w:tcPr><w:p><w:pPr><w:spacing w:after="0" w:line="240" w:lineRule="auto"/><w:jc w:val="left"/></w:pPr><w:r><w:rPr>{b}<w:sz w:val="18"/><w:szCs w:val="18"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r></w:p></w:tc>"#,
        esc(text)
    )
}

fn row(texts: &[&str], header: bool) -> String {
    let pr = if header { "<w:trPr><w:tblHeader/><w:cantSplit/></w:trPr>" } else { "<w:trPr><w:cantSplit/></w:trPr>" };
    let cells: String = texts.iter().zip(WIDTHS).map(|(t, w)| cell(t, w, header)).collect();
    format!("<w:tr>{pr}{cells}</w:tr>")
}

fn table(c: &Chapter) -> String {
    let border = |side: &str| format!(r#"<w:{side} w:val="single" w:sz="4" w:space="0" w:color="808080"/>"#);
    let borders: String = ["top", "left", "bottom", "right", "insideH", "insideV"].iter().map(|s| border(s)).collect();
    let grid: String = WIDTHS.iter().map(|w| format!(r#"<w:gridCol w:w="{w}"/>"#)).collect();
    let mut out = format!(r#"<w:tbl><w:tblPr><w:tblW w:w="5000" w:type="pct"/><w:tblLayout w:type="fixed"/><w:tblBorders>{borders}</w:tblBorders><w:tblCellMar><w:left w:w="60" w:type="dxa"/><w:right w:w="60" w:type="dxa"/></w:tblCellMar></w:tblPr><w:tblGrid>{grid}</w:tblGrid>"#);
    out.push_str(&row(&c.columns, true));
    for (i, line) in c.matrix.iter().enumerate() {
        let n = (i + 1).to_string();
        let mut texts: Vec<&str> = vec![&n, &line.document];
        texts.extend(line.cells.iter().map(String::as_str));
        out.push_str(&row(&texts, false));
    }
    out.push_str("</w:tbl>");
    out
}

/// The .docx bytes: portrait chapter text, then a landscape section for the matrix.
pub fn render(c: &Chapter) -> AppResult<Vec<u8>> {
    let mut body = para("Title", c.title);
    body.push_str(&para("Note", c.lead));
    for (i, (title, paragraphs)) in c.sections.iter().enumerate() {
        body.push_str(&para("Heading2", &format!("2.{} {title}", i + 1)));
        paragraphs.iter().for_each(|p| body.push_str(&para("Normal", p)));
    }
    body.push_str(&para("Heading1", c.refs_title));
    c.references.iter().for_each(|r| body.push_str(&para("Reference", r)));
    if !c.matrix.is_empty() {
        // The paragraph carrying this sectPr ends the portrait section.
        body.push_str(&format!(r#"<w:p><w:pPr><w:sectPr><w:pgSz w:w="11906" w:h="16838"/>{MARGIN}</w:sectPr></w:pPr></w:p>"#));
        body.push_str(&para("Heading1", c.matrix_title));
        body.push_str(&table(c));
    }
    let page = if c.matrix.is_empty() { r#"<w:pgSz w:w="11906" w:h="16838"/>"# } else { r#"<w:pgSz w:w="16838" w:h="11906" w:orient="landscape"/>"# };
    let document = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}<w:sectPr>{page}{MARGIN}</w:sectPr></w:body></w:document>"#
    );
    package(c.title, &document)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn writes_drafts_references_and_a_landscape_matrix() {
        let c = Chapter {
            title: "Bab 2", lead: "Draf", sections: vec![("Federated <TinyML>".into(), vec!["Teks (A, 2020).".into()])],
            refs_title: "Daftar Pustaka", references: vec!["A (2020). T.".into()], matrix_title: "Lampiran",
            columns: ["No", "Dokumen", "Tujuan", "Metode", "Data", "Hasil", "Keterbatasan"],
            matrix: vec![MatrixLine { document: "A (2020). T".into(), cells: ["a".into(), "m".into(), "d".into(), "r & s".into(), String::new()] }],
        };
        let bytes = render(&c).unwrap();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let mut xml = String::new();
        zip.by_name("word/document.xml").unwrap().read_to_string(&mut xml).unwrap();
        assert!(xml.contains("2.1 Federated &lt;TinyML&gt;") && xml.contains("r &amp; s"));
        assert!(xml.contains(r#"w:orient="landscape""#) && xml.contains("<w:tblHeader/>"));
    }
}
