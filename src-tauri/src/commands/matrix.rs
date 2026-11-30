use super::export::{ask_path, file_name, Saved};
use crate::db::matrix::{self, MatrixPage};
use crate::error::{AppError, AppResult};
use crate::export::csv_out::safe_cell;
use crate::AppState;
use tauri::{AppHandle, State};

const PAGE_SIZES: [i64; 3] = [50, 100, 200];

#[tauri::command(async)]
pub fn literature_matrix(state: State<'_, AppState>, query: String, offset: i64, limit: i64) -> AppResult<MatrixPage> {
    if query.chars().count() > 200 || !(0..=1_000_000).contains(&offset) || !PAGE_SIZES.contains(&limit) {
        return Err(AppError::Invalid(crate::tr!("parameter matriks tidak valid", "invalid matrix parameters").into()));
    }
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    matrix::page(&conn, &query, offset, limit)
}

/// `column` is one of the matrix column ids; the text is validated in `matrix::save`.
#[tauri::command(async)]
pub fn save_matrix_cell(state: State<'_, AppState>, paper_id: i64, column: String, text: String) -> AppResult<()> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    matrix::save(&conn, paper_id, &column, &text)
}

/// The whole matrix as CSV, through the native save dialog. None when cancelled.
#[tauri::command(async)]
pub fn export_matrix(app: AppHandle, state: State<'_, AppState>) -> AppResult<Option<Saved>> {
    let page = {
        let conn = state.db.lock().map_err(|_| AppError::Internal)?;
        matrix::page(&conn, "", 0, 0)?
    };
    let title = crate::tr!("Simpan matriks literatur", "Save literature matrix");
    let Some(path) = ask_path(&app, title, "matriks-literatur.csv".into(), "CSV", "csv")? else { return Ok(None) };
    let mut out = Vec::from(&b"\xEF\xBB\xBF"[..]);
    {
        let mut w = csv::Writer::from_writer(&mut out);
        let head = crate::tr!(
            ["Judul", "Tahun", "Penulis", "Sumber", "Tujuan", "Metode", "Data", "Hasil", "Keterbatasan"],
            ["Title", "Year", "Authors", "Source", "Aim", "Method", "Data", "Result", "Limitation"]
        );
        w.write_record(head).map_err(|_| AppError::Internal)?;
        for r in &page.rows {
            let year = r.year.map(|y| y.to_string()).unwrap_or_default();
            let fixed = [r.title.as_str(), year.as_str(), r.authors.as_str(), r.source.as_deref().unwrap_or("")];
            let record: Vec<String> = fixed.iter().copied().chain(r.cells.iter().map(String::as_str)).map(safe_cell).collect();
            w.write_record(&record).map_err(|_| AppError::Internal)?;
        }
        w.flush().map_err(|_| AppError::Internal)?;
    }
    std::fs::write(&path, out).map_err(|_| AppError::Invalid(crate::tr!("file tidak bisa disimpan di lokasi itu", "the file cannot be saved there").into()))?;
    Ok(Some(Saved { file: file_name(&path), count: page.rows.len() }))
}
