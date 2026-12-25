//! Which AI provider the language-model features use, and its endpoints and models.
//! The choice is app-wide (not per project) and kept in a small file in the data folder;
//! each provider's key stays in the OS keychain.

use crate::error::{AppError, AppResult};
use crate::secrets::{self, Service};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Provider {
    Openai,
    Gemini,
    Deepseek,
}

/// Endpoints and models of one provider. Endpoints use HTTPS on the provider's own API host.
struct Spec {
    name: &'static str,
    label: &'static str,
    service: Service,
    chat_url: &'static str,
    /// None when the provider has no embedding API (semantic topics are then unavailable).
    embed_url: Option<&'static str>,
    /// Small, inexpensive models; screening and naming need judgement, not depth.
    chat_model: &'static str,
    embed_model: &'static str,
    /// The model the research agent plans with; it must support function tools.
    agent_model: &'static str,
}

const ALL: [Provider; 3] = [Provider::Openai, Provider::Gemini, Provider::Deepseek];

const OPENAI: Spec = Spec {
    name: "openai", label: "OpenAI", service: Service::Openai,
    chat_url: "https://api.openai.com/v1/chat/completions", embed_url: Some("https://api.openai.com/v1/embeddings"),
    chat_model: "gpt-6.1-terra", embed_model: "text-embedding-3-small", agent_model: "gpt-6.2-astra",
};
const GEMINI: Spec = Spec {
    name: "gemini", label: "Google Gemini", service: Service::Gemini,
    chat_url: "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions",
    embed_url: Some("https://generativelanguage.googleapis.com/v1beta/openai/embeddings"),
    chat_model: "gemini-3.5-flash-lite", embed_model: "gemini-embedding-001", agent_model: "gemini-4-hydrogen",
};
const DEEPSEEK: Spec = Spec {
    name: "deepseek", label: "DeepSeek", service: Service::Deepseek,
    chat_url: "https://api.deepseek.com/chat/completions", embed_url: None,
    chat_model: "deepseek-flash", embed_model: "none", agent_model: "deepseek-v4-pro",
};

impl Provider {
    fn spec(self) -> &'static Spec {
        match self {
            Provider::Openai => &OPENAI,
            Provider::Gemini => &GEMINI,
            Provider::Deepseek => &DEEPSEEK,
        }
    }
    pub fn label(self) -> &'static str { self.spec().label }
    pub fn service(self) -> Service { self.spec().service }
    pub fn chat_url(self) -> &'static str { self.spec().chat_url }
    pub fn chat_model(self) -> &'static str { self.spec().chat_model }
    pub fn embed_model(self) -> &'static str { self.spec().embed_model }
    pub fn agent_model(self) -> &'static str { self.spec().agent_model }
    /// The embedding endpoint, or a clear message that this provider has none.
    pub fn embed_url(self) -> AppResult<&'static str> {
        self.spec().embed_url.ok_or_else(|| AppError::Invalid(crate::tr!(
            format!("{} tidak menyediakan vektor makna; pilih OpenAI atau Google Gemini di Pengaturan untuk topik semantik", self.label()),
            format!("{} offers no meaning vectors; choose OpenAI or Google Gemini in Settings for semantic topics", self.label())
        )))
    }
    /// The least reasoning a provider's chat model accepts; OpenAI's no longer take "minimal".
    pub fn least_effort(self) -> &'static str { if self == Provider::Openai { "low" } else { "minimal" } }
    /// JSON answers follow a strict schema; otherwise only a JSON object is promised.
    pub fn strict_json(self) -> bool { self != Provider::Deepseek }
}

/// The company behind a stored model name, for the methods paragraph.
pub fn vendor_of(model: &str) -> &'static str {
    if model.starts_with("gemini") { "Google" } else if model.starts_with("deepseek") { "DeepSeek" } else { "OpenAI" }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);
const FILE: &str = "ai-provider";

pub fn current() -> Provider {
    ALL.get(CURRENT.load(Ordering::Relaxed) as usize).copied().unwrap_or(Provider::Openai)
}

fn store(p: Provider) {
    CURRENT.store(ALL.iter().position(|a| *a == p).unwrap_or(0) as u8, Ordering::Relaxed);
}

/// Reads the saved choice at start-up; anything unreadable means OpenAI, the original default.
pub fn load(dir: &Path) {
    let saved = std::fs::read_to_string(dir.join(FILE)).unwrap_or_default();
    store(ALL.into_iter().find(|p| p.spec().name == saved.trim()).unwrap_or(Provider::Openai));
}

pub fn save(dir: &Path, p: Provider) -> AppResult<()> {
    std::fs::write(dir.join(FILE), p.spec().name).map_err(|_| AppError::Internal)?;
    store(p);
    Ok(())
}

/// The provider in use and its key, for one feature run.
#[derive(Clone)]
pub struct Ai {
    pub provider: Provider,
    pub key: String,
}

/// The current provider with its stored key, or a clear message that the key is needed.
/// Keychain access runs off the async workers.
pub async fn ai() -> AppResult<Ai> {
    let provider = current();
    let key = tauri::async_runtime::spawn_blocking(move || secrets::get(provider.service()))
        .await
        .map_err(|_| AppError::Internal)??
        .ok_or_else(|| AppError::Invalid(crate::tr!(
            format!("isi kunci API {} dulu di Pengaturan", provider.label()),
            format!("add a {} API key in Settings first", provider.label())
        )))?;
    Ok(Ai { provider, key })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choice_is_saved_and_read_back() {
        let dir = std::env::temp_dir().join(format!("celah-ai-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for p in ALL {
            save(&dir, p).unwrap();
            CURRENT.store(9, Ordering::Relaxed);
            load(&dir);
            assert_eq!(current(), p);
        }
        store(Provider::Openai);
        std::fs::write(dir.join(FILE), "something else").unwrap();
        load(&dir);
        assert_eq!(current(), Provider::Openai);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
