//! Research agent: OpenAI plans, Celah's own functions do the work. The conversation is
//! kept locally; each tool call is shown as a step, logged, and the ones that change the
//! collection pause until the user approves them.

mod exec;
mod exec_ai;
mod run;
pub mod tools;

pub use run::{Pending, Run, Step};

use crate::db::agent_log;
use crate::error::{AppError, AppResult};
use crate::openai::{chat_tools::turn, responses::text_of};
use crate::{state::{other_project, Opening}, AppState};
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter};

const MAX_TURNS: usize = 14;
const MAX_TOOL_OUTPUT: usize = 9000;
pub const EVENT: &str = "agent-step";

fn instructions() -> String {
    let lang = if crate::lang::english() { "English" } else { "formal academic Indonesian (bahasa Indonesia baku), in plain professional wording" };
    format!(
        "You are the research assistant inside Celah, a desktop app for bibliometric analysis and research gap finding. \
         Use the tools to answer from the user's own collection; never invent papers, numbers or quotes, and say when data is missing. \
         Prefer a few well-chosen tool calls. Gap keys come from list_gaps, topic ids from semantic_topics. \
         Write the final answer in {lang}: short paragraphs or numbered points, with the evidence and numbers you used, \
         and name the Celah screen where the user can look further (Gap Explorer, Tema peluang, Konseptual, Laporan & ekspor). \
         Describe shares as the percentage of papers that carry a keyword; in Indonesian never use the word \"pangsa\". \
         A small table is allowed when it helps compare numbers."
    )
}

/// Streams progress to the window; tests run without one.
fn emit(app: Option<&AppHandle>, run: &Run) {
    if let Some(app) = app { let _ = app.emit(EVENT, run.clone()); }
}

async fn call(state: &AppState, key: &crate::ai::Ai, name: &str, args: &Value) -> AppResult<exec::Out> {
    match name {
        "collection_overview" => exec::overview(state),
        "list_gaps" => exec::list_gaps(state, args),
        "trend_forecast" => exec::forecast(state),
        "semantic_topics" => exec::topics(state),
        "search_collection" => exec::search_collection(state, args),
        "deep_check_gap" => exec_ai::deep(state, key, args).await,
        "build_vectors" => exec_ai::vectors(state, key).await,
        "find_conflicts" => exec_ai::conflicts(state, key, args).await,
        "write_review_draft" => exec_ai::draft(state, key, args).await,
        "search_literature" => exec_ai::search(state, args).await,
        "screening_suggestions" => exec_ai::screening(state, key, args).await,
        _ => Err(AppError::Invalid(crate::tr!("alat tidak dikenal", "unknown tool").into())),
    }
}

/// The project of this conversation, as long as it is still the open one.
fn project(state: &AppState, run: &mut Run) -> AppResult<Opening> {
    let now = state.opening();
    if *run.opening.get_or_insert(now) == now { Ok(now) } else { Err(other_project()) }
}

/// Runs one tool and records its output in the conversation, the steps and the log.
/// One function call from the model: tool name, parsed arguments, call id.
struct ToolCall<'a>(&'a str, &'a Value, &'a str);

async fn perform(app: Option<&AppHandle>, state: &AppState, key: &crate::ai::Ai, run: &mut Run, tc: ToolCall<'_>, approved: Option<bool>) -> AppResult<()> {
    let ToolCall(name, args, call_id) = tc;
    let opening = project(state, run)?;
    let label = tools::label(name).to_string();
    run.steps.push(Step { tool: name.into(), label: label.clone(), status: "running".into(), summary: String::new() });
    emit(app, run);
    let (output, status, summary) = match call(state, key, name, args).await {
        Ok((v, s)) => (v.to_string(), "done", s),
        Err(e) => (json!({ "error": e.to_string() }).to_string(), "error", e.to_string()),
    };
    let output: String = output.chars().take(MAX_TOOL_OUTPUT).collect();
    if let Some(step) = run.steps.last_mut() { (step.status, step.summary) = (status.into(), summary.clone()); }
    run.input.push(json!({ "type": "function_call_output", "call_id": call_id, "output": output }));
    let conn = state.db_of(opening)?;
    agent_log::record(&conn, &run.id, name, &args.to_string(), &summary, approved, key.provider.agent_model())
}

/// Continues the conversation until an answer, an approval request, or the turn limit.
pub async fn drive(app: Option<&AppHandle>, state: &AppState, key: &crate::ai::Ai, run: &mut Run) -> AppResult<()> {
    let tools = tools::schemas();
    for _ in 0..MAX_TURNS {
        project(state, run)?;
        let output = turn(&state.http, key, &instructions(), &run.input, &tools).await?;
        run.input.extend(output.iter().cloned());
        let calls: Vec<&Value> = output.iter().filter(|o| o["type"] == "function_call").collect();
        if calls.is_empty() {
            run.answer = Some(text_of(&output));
            emit(app, run);
            return Ok(());
        }
        for c in calls {
            let name = c["name"].as_str().unwrap_or("").to_string();
            let call_id = c["call_id"].as_str().unwrap_or("").to_string();
            let args: Value = serde_json::from_str(c["arguments"].as_str().unwrap_or("{}")).unwrap_or(json!({}));
            if tools::needs_approval(&name) {
                // The approval waits here; any later calls in this turn are dropped and the model
                // sees only this one answered, which it handles by asking again if still needed.
                drop_unanswered(&mut run.input, &call_id);
                run.pending = Some(Pending { label: tools::label(&name).into(), tool: name, arguments: args, call_id });
                emit(app, run);
                return Ok(());
            }
            perform(app, state, key, run, ToolCall(&name, &args, &call_id), None).await?;
        }
    }
    run.error = Some(crate::tr!("asisten berhenti setelah batas langkah; persempit permintaan Anda", "the assistant stopped at the step limit; narrow your request").into());
    emit(app, run);
    Ok(())
}

/// Removes calls that have no output yet, except `keep`, so every call sent back is answered.
fn drop_unanswered(input: &mut Vec<Value>, keep: &str) {
    let answered: Vec<String> = input.iter().filter(|i| i["type"] == "function_call_output").filter_map(|i| i["call_id"].as_str().map(str::to_string)).collect();
    input.retain(|i| i["type"] != "function_call" || i["call_id"].as_str().is_some_and(|id| id == keep || answered.iter().any(|a| a == id)));
}

/// Applies the user's decision on the pending step, then continues.
pub async fn decide(app: Option<&AppHandle>, state: &AppState, key: &crate::ai::Ai, run: &mut Run, approve: bool) -> AppResult<()> {
    let opening = project(state, run)?;
    let p = run.pending.take().ok_or_else(|| AppError::Invalid(crate::tr!("tidak ada langkah yang menunggu persetujuan", "no step is waiting for approval").into()))?;
    if approve {
        perform(app, state, key, run, ToolCall(&p.tool, &p.arguments, &p.call_id), Some(true)).await?;
    } else {
        run.steps.push(Step { tool: p.tool.clone(), label: p.label, status: "declined".into(), summary: crate::tr!("ditolak oleh pengguna", "declined by the user").into() });
        run.input.push(json!({ "type": "function_call_output", "call_id": p.call_id, "output": "{\"error\":\"The user declined this action. Continue without it.\"}" }));
        let conn = state.db_of(opening)?;
        agent_log::record(&conn, &run.id, &p.tool, &p.arguments.to_string(), "declined", Some(false), key.provider.agent_model())?;
    }
    drive(app, state, key, run).await
}
