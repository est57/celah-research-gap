//! Commands of the research agent. One conversation at a time lives in memory; its steps
//! stream to the window as events while it runs, and every tool call is logged.

use crate::agent::{self, Run};
use crate::error::{AppError, AppResult};
use crate::{openai, tr, AppState};
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, State};

#[derive(Default)]
pub struct AgentStore {
    run: Mutex<Option<Run>>,
    busy: AtomicBool,
}

/// Clears the busy flag however the run ends.
struct Busy<'a>(&'a AtomicBool);
impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

fn claim(store: &AgentStore) -> AppResult<Busy<'_>> {
    if store.busy.swap(true, Ordering::SeqCst) {
        return Err(AppError::Invalid(tr!("asisten masih bekerja; tunggu sampai selesai", "the assistant is still working; wait until it finishes").into()));
    }
    Ok(Busy(&store.busy))
}

fn finish(store: &AgentStore, run: Run, result: AppResult<()>) -> AppResult<Run> {
    let mut run = run;
    if let Err(e) = result { run.error = Some(e.to_string()); }
    *store.run.lock().map_err(|_| AppError::Internal)? = Some(run.clone());
    Ok(run)
}

/// Starts a new conversation (or continues the current one when `follow_up` is true).
#[tauri::command]
pub async fn agent_start(app: AppHandle, state: State<'_, AppState>, store: State<'_, AgentStore>, prompt: String, follow_up: bool) -> AppResult<Run> {
    let prompt: String = prompt.trim().chars().filter(|c| !c.is_control() || *c == '\n').collect();
    if prompt.chars().count() < 3 || prompt.chars().count() > 2000 {
        return Err(AppError::Invalid(tr!("tulis permintaan 3 sampai 2.000 karakter", "write a request of 3 to 2,000 characters").into()));
    }
    let _busy = claim(&store)?;
    let key = openai::key().await?;
    let previous = if follow_up { store.run.lock().map_err(|_| AppError::Internal)?.clone().filter(|r| r.pending.is_none() && r.provider == Some(key.provider) && r.opening == Some(state.opening())) } else { None };
    let mut run = previous.unwrap_or_else(|| {
        let id = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        Run { id: format!("run-{id}"), ..Default::default() }
    });
    run.prompt = prompt.clone();
    run.provider = Some(key.provider);
    (run.answer, run.error) = (None, None);
    run.input.push(json!({ "role": "user", "content": prompt }));
    let result = agent::drive(Some(&app), &state, &key, &mut run).await;
    finish(&store, run, result)
}

#[tauri::command]
pub async fn agent_decide(app: AppHandle, state: State<'_, AppState>, store: State<'_, AgentStore>, approve: bool) -> AppResult<Run> {
    let _busy = claim(&store)?;
    let key = openai::key().await?;
    let mut run = store.run.lock().map_err(|_| AppError::Internal)?.clone()
        .ok_or_else(|| AppError::Invalid(tr!("tidak ada percakapan yang aktif", "there is no active conversation").into()))?;
    if run.provider != Some(key.provider) {
        return Err(AppError::Invalid(tr!("penyedia AI telah diganti; mulai percakapan baru", "the AI provider was changed; start a new conversation").into()));
    }
    let result = agent::decide(Some(&app), &state, &key, &mut run, approve).await;
    finish(&store, run, result)
}

#[tauri::command(async)]
pub fn agent_current(store: State<'_, AgentStore>) -> AppResult<Option<Run>> {
    Ok(store.run.lock().map_err(|_| AppError::Internal)?.clone())
}

#[tauri::command(async)]
pub fn agent_reset(store: State<'_, AgentStore>) -> AppResult<()> {
    if store.busy.load(Ordering::SeqCst) {
        return Err(AppError::Invalid(tr!("asisten masih bekerja; tunggu sampai selesai", "the assistant is still working; wait until it finishes").into()));
    }
    *store.run.lock().map_err(|_| AppError::Internal)? = None;
    Ok(())
}
