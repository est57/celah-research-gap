//! Exports chapter 2 as Word: saved review drafts, one reference list, and the
//! literature matrix (cells written by the researcher or by AI) as an appendix.

use super::export::{ask_path, file_name, Saved};
use crate::analysis::review_draft::load;
use crate::db::{matrix, review_drafts};
use crate::error::{AppError, AppResult};
use crate::report::chapter::{render, Chapter, MatrixLine};
use crate::{tr, AppState};
use tauri::{AppHandle, State};

/// Rows only drafted from abstracts are left out unless nothing else exists, then the
/// most cited ones are shown so the appendix is never empty.
const DRAFT_ROWS: usize = 30;

#[tauri::command(async)]
pub fn export_chapter(app: AppHandle, state: State<'_, AppState>) -> AppResult<Option<Saved>> {
    let (bytes, sections) = build(state.inner())?;
    let name = tr!("bab-2-tinjauan-pustaka.docx", "chapter-2-literature-review.docx");
    let Some(path) = ask_path(&app, tr!("Simpan bab 2", "Save chapter 2"), name.into(), "Word", "docx")? else { return Ok(None) };
    std::fs::write(&path, bytes).map_err(|_| AppError::Invalid(tr!("file tidak bisa disimpan di lokasi itu", "the file cannot be saved there").into()))?;
    Ok(Some(Saved { file: file_name(&path), count: sections }))
}

/// The chapter as .docx bytes, and how many topic sections it has.
pub fn build(state: &AppState) -> AppResult<(Vec<u8>, usize)> {
    let (sections, mut references, lines) = {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        let drafts = review_drafts::list(&conn)?;
        let rows = matrix::page(&conn, "", 0, 0)?.rows;
        let worked: Vec<_> = rows.iter().filter(|r| r.origin.iter().any(|o| *o != "draft")).collect();
        let chosen: Vec<_> = if worked.is_empty() { rows.iter().take(DRAFT_ROWS).collect() } else { worked };
        let mut refs: Vec<String> = drafts.iter().flat_map(|d| d.references.clone()).collect();
        let mut lines = Vec::new();
        for r in chosen {
            let Ok((c, _, _)) = load(&conn, r.paper_id) else { continue };
            let (who, year) = c.short.rsplit_once(", ").unwrap_or((c.short.as_str(), ""));
            lines.push(MatrixLine { document: format!("{who} ({year}). {}", r.title), cells: r.cells.clone() });
            refs.push(c.full);
        }
        (drafts.into_iter().map(|d| (d.title, d.paragraphs)).collect::<Vec<_>>(), refs, lines)
    };
    if sections.is_empty() && lines.is_empty() {
        return Err(AppError::Invalid(tr!("belum ada draf tinjauan atau matriks untuk diekspor", "there is no review draft or matrix to export yet").into()));
    }
    references.sort_by_key(|r| r.to_lowercase());
    references.dedup();
    let lead = tr!(
        format!("Draf disusun Celah dari {} topik dan {} dokumen di matriks literatur. Paragraf ditulis AI dari abstrak; periksa setiap klaim sebelum dipakai.", sections.len(), lines.len()),
        format!("Draft built by Celah from {} topics and {} documents in the literature matrix. Paragraphs were written by AI from abstracts; check every claim before use.", sections.len(), lines.len())
    );
    let chapter = Chapter {
        title: tr!("Bab 2 Tinjauan Pustaka (draf)", "Chapter 2 Literature Review (draft)"),
        lead: &lead,
        sections,
        refs_title: tr!("Daftar Pustaka", "References"),
        references,
        matrix_title: tr!("Lampiran: Matriks Literatur", "Appendix: Literature Matrix"),
        columns: tr!(
            ["No", "Dokumen", "Tujuan", "Metode", "Data", "Hasil", "Keterbatasan"],
            ["No", "Document", "Aim", "Method", "Data", "Result", "Limitation"]
        ),
        matrix: lines,
    };
    Ok((render(&chapter)?, chapter.sections.len()))
}
