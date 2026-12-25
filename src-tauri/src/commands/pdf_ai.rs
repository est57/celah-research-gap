//! Reads an article's PDF with the chosen AI provider. Nothing is sent before the window
//! has shown what goes where and the researcher has agreed.

use crate::ai::{self, Provider};
use crate::db::{pdf_ai, pdf_quotes::{self, PdfInfo}};
use crate::error::{AppError, AppResult};
use crate::fulltext::{self, ai as reader};
use crate::{ai_cost, openai, text, tr, AppState};
use serde::Serialize;
use tauri::State;

const MAX_NAME: usize = 200;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub provider: Provider,
    pub label: &'static str,
    /// Pages sent, from the first; the reference list and anything over the limit stay out.
    pub pages: usize,
    pub words: usize,
    /// Rough cost in US dollars.
    pub cost_usd: f64,
    pub title_found: bool,
}

fn title(state: &AppState, id: i64) -> AppResult<String> {
    let conn = state.db.lock().map_err(|_| AppError::Internal)?;
    pdf_quotes::title(&conn, id)?.ok_or_else(|| AppError::Invalid(tr!("dokumen tidak ditemukan", "document not found").into()))
}

/// What reading this PDF would send, and to whom. Sends nothing.
#[tauri::command]
pub async fn pdf_ai_preview(state: State<'_, AppState>, id: i64, pages: Vec<String>) -> AppResult<Preview> {
    fulltext::check(&pages)?;
    let title = title(state.inner(), id)?;
    let provider = ai::ai().await?.provider;
    let sent = reader::sent(&pages);
    Ok(Preview {
        provider,
        label: provider.label(),
        pages: sent.len(),
        words: sent.iter().map(|p| p.split_whitespace().count()).sum(),
        cost_usd: ai_cost::article(provider, sent.iter().map(|p| p.chars().count()).sum()),
        title_found: fulltext::title_found(&title, &pages),
    })
}

#[derive(Serialize)]
pub struct Outcome {
    pub info: Option<PdfInfo>,
    pub filled: usize,
    /// Cells the researcher had written; they stay as they are.
    pub kept: usize,
    /// Answers without a sentence that is in the PDF.
    pub dropped: usize,
}

/// Sends the text to `provider`, the one shown in the preview, and stores the answers whose
/// quote is in the PDF. The file also becomes the document's attached PDF.
#[tauri::command]
pub async fn read_pdf_ai(state: State<'_, AppState>, id: i64, file_name: String, pages: Vec<String>, provider: Provider) -> AppResult<Outcome> {
    let opening = state.opening();
    fulltext::check(&pages)?;
    let before = title(state.inner(), id)?;
    let ai = ai::ai().await?;
    if ai.provider != provider {
        return Err(AppError::Invalid(tr!("penyedia AI telah diganti; ulangi pembacaan", "the AI provider was changed; start the reading again").into()));
    }
    let sent = reader::sent(&pages);
    let reply = openai::chat_json(&state.http, &ai, &reader::system(), &reader::article(&before, &sent), "article", reader::schema(), openai::Effort::Low).await?;
    let reading = reader::parse(&reply, &sent);

    let mut conn = state.db_of(opening)?;
    // Another project may have been opened while the AI was reading.
    if pdf_quotes::title(&conn, id)?.as_deref() != Some(before.as_str()) {
        return Err(AppError::Invalid(tr!("dokumen berubah selama dibaca AI; hasilnya tidak disimpan", "the document changed while AI was reading; nothing was saved").into()));
    }
    let tx = conn.transaction()?;
    pdf_quotes::write(&tx, id, &text::clean(&file_name, MAX_NAME), pages.len(), fulltext::title_found(&before, &pages), &fulltext::quotes(&pages))?;
    let (filled, kept) = pdf_ai::save(&tx, id, &reading, ai.provider.chat_model())?;
    tx.commit()?;
    Ok(Outcome { info: pdf_quotes::info(&conn, id)?, filled, kept, dropped: reading.dropped })
}
