//! State of one agent conversation, as shown to the window.

use serde::Serialize;
use serde_json::Value;

#[derive(Serialize, Clone)]
pub struct Step {
    pub tool: String,
    pub label: String,
    /// "running", "done", "error", "waiting" or "declined".
    pub status: String,
    pub summary: String,
}

#[derive(Serialize, Clone)]
pub struct Pending {
    pub tool: String,
    pub label: String,
    pub arguments: Value,
    #[serde(skip)]
    pub call_id: String,
}

#[derive(Serialize, Clone, Default)]
pub struct Run {
    pub id: String,
    pub prompt: String,
    pub steps: Vec<Step>,
    pub pending: Option<Pending>,
    pub answer: Option<String>,
    pub error: Option<String>,
    #[serde(skip)]
    pub input: Vec<Value>,
    /// Provider the conversation runs on; its items cannot move to another provider.
    #[serde(skip)]
    pub provider: Option<crate::ai::Provider>,
    /// Project the conversation is about; its steps never touch another one.
    #[serde(skip)]
    pub opening: Option<crate::state::Opening>,
}
