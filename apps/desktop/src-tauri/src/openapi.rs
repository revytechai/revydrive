//! OpenAPI / OpenAI-compatible LLM Gateway Client for REVYDrive.
//!
//! Provides first-class integration with LiteLLM, Ollama, vLLM, and any OpenAI-compatible API
//! endpoint (such as REVYTECH fleet gateway https://llm.cloudbsd.org).
//! Adheres to CloudBSD configuration guidelines (XDG Base Directory, strict RFC 8259 JSON).

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Default endpoints to probe or fall back to
pub const DEFAULT_LOCAL_OLLAMA: &str = "http://127.0.0.1:11434/v1";
pub const DEFAULT_LOCAL_LITELLM: &str = "http://127.0.0.1:4000/v1";
pub const DEFAULT_FLEET_GATEWAY: &str = "https://llm.cloudbsd.org/v1";

/// Standard timeouts
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(5);
pub const CHAT_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenApiConfig {
    pub base_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayProbeResult {
    pub reachable: bool,
    pub base_url: String,
    pub status: u16,
    pub models: Vec<String>,
    pub latency_ms: u64,
    pub error: Option<String>,
}

fn config_path() -> PathBuf {
    if let Ok(dir) = std::env::var("XDG_CONFIG_HOME") {
        PathBuf::from(dir).join("revydrive").join("config.json")
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".config").join("revydrive").join("config.json")
    } else {
        PathBuf::from(".config/revydrive/config.json")
    }
}

/// Reads saved config from `$XDG_CONFIG_HOME/revydrive/config.json` if it exists.
pub fn load_saved_config() -> Option<OpenApiConfig> {
    let path = config_path();
    if !path.exists() {
        return None;
    }
    let data = fs::read_to_string(&path).ok()?;
    let val: Value = serde_json::from_str(&data).ok()?;
    let base_url = val.get("base_url").and_then(|v| v.as_str())?.to_string();
    let api_key = val.get("api_key").and_then(|v| v.as_str()).map(|s| s.to_string());
    let default_model = val.get("default_model").and_then(|v| v.as_str()).map(|s| s.to_string());
    Some(OpenApiConfig {
        base_url,
        api_key,
        default_model,
    })
}

/// Saves config strictly to `$XDG_CONFIG_HOME/revydrive/config.json`.
pub fn save_config(config: &OpenApiConfig) -> Result<(), String> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {e}"))?;
    }
    let json_str = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Serialization error: {e}"))?;
    fs::write(&path, json_str).map_err(|e| format!("Failed to write config file: {e}"))?;
    Ok(())
}

/// Resolves the effective OpenAPI gateway configuration with hierarchical overrides:
/// Explicit parameter -> Env variables -> Saved XDG config -> Default fallback.
pub fn resolve_config(
    explicit_base: Option<&str>,
    explicit_key: Option<&str>,
    explicit_model: Option<&str>,
) -> OpenApiConfig {
    let saved = load_saved_config();

    // Base URL resolution
    let base_url = explicit_base
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .or_else(|| std::env::var("REVYDRIVE_API_BASE").ok().filter(|s| !s.trim().is_empty()))
        .or_else(|| std::env::var("OPENAI_BASE_URL").ok().filter(|s| !s.trim().is_empty()))
        .or_else(|| std::env::var("OPENAI_API_BASE").ok().filter(|s| !s.trim().is_empty()))
        .or_else(|| std::env::var("LITELLM_URL").ok().filter(|s| !s.trim().is_empty()))
        .or_else(|| saved.as_ref().map(|s| s.base_url.clone()))
        .unwrap_or_else(|| {
            // Default: check if local Ollama responds, else fallback to LiteLLM / Ollama
            DEFAULT_LOCAL_OLLAMA.to_string()
        });

    // API Key resolution
    let api_key = explicit_key
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string())
        .or_else(|| std::env::var("REVYDRIVE_API_KEY").ok().filter(|s| !s.trim().is_empty()))
        .or_else(|| std::env::var("OPENAI_API_KEY").ok().filter(|s| !s.trim().is_empty()))
        .or_else(|| std::env::var("LITELLM_API_KEY").ok().filter(|s| !s.trim().is_empty()))
        .or_else(|| saved.as_ref().and_then(|s| s.api_key.clone()));

    // Model resolution
    let default_model = explicit_model
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string())
        .or_else(|| std::env::var("REVYDRIVE_MODEL").ok().filter(|s| !s.trim().is_empty()))
        .or_else(|| std::env::var("OPENAI_MODEL").ok().filter(|s| !s.trim().is_empty()))
        .or_else(|| saved.as_ref().and_then(|s| s.default_model.clone()));

    OpenApiConfig {
        base_url,
        api_key,
        default_model,
    }
}

fn http_agent(timeout: Duration) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(4))
        .timeout_read(timeout)
        .timeout_write(Duration::from_secs(10))
        .build()
}

/// Probes an OpenAI-compatible / LiteLLM / Ollama endpoint.
pub fn probe_gateway(base_url: &str, api_key: Option<&str>) -> GatewayProbeResult {
    let clean_base = base_url.trim().trim_end_matches('/');
    let models_url = if clean_base.ends_with("/v1") {
        format!("{clean_base}/models")
    } else {
        format!("{clean_base}/v1/models")
    };

    let start = Instant::now();
    let agent = http_agent(PROBE_TIMEOUT);
    let mut req = agent.get(&models_url);
    if let Some(key) = api_key.filter(|k| !k.trim().is_empty()) {
        req = req.set("Authorization", &format!("Bearer {}", key.trim()));
    }

    match req.call() {
        Ok(resp) => {
            let latency_ms = start.elapsed().as_millis() as u64;
            let status = resp.status();
            let mut models = Vec::new();
            if let Ok(body) = resp.into_string() {
                if let Ok(val) = serde_json::from_str::<Value>(&body) {
                    if let Some(data) = val.get("data").and_then(|d| d.as_array()) {
                        for item in data {
                            if let Some(id) = item.get("id").and_then(|i| i.as_str()) {
                                models.push(id.to_string());
                            }
                        }
                    } else if let Some(items) = val.get("models").and_then(|m| m.as_array()) {
                        for item in items {
                            if let Some(name) = item.get("name").and_then(|n| n.as_str()) {
                                models.push(name.to_string());
                            }
                        }
                    }
                }
            }
            GatewayProbeResult {
                reachable: true,
                base_url: clean_base.to_string(),
                status,
                models,
                latency_ms,
                error: None,
            }
        }
        Err(ureq::Error::Status(status, resp)) => {
            let latency_ms = start.elapsed().as_millis() as u64;
            let err_body = resp.into_string().unwrap_or_default();
            GatewayProbeResult {
                reachable: true,
                base_url: clean_base.to_string(),
                status,
                models: Vec::new(),
                latency_ms,
                error: Some(format!("HTTP {status}: {err_body}")),
            }
        }
        Err(ureq::Error::Transport(t)) => {
            let latency_ms = start.elapsed().as_millis() as u64;
            // Also attempt fallback if Ollama root without /v1
            if clean_base.contains("11434") {
                let tags_url = format!("{clean_base}/api/tags");
                let alt_req = agent.get(&tags_url);
                if let Ok(alt_resp) = alt_req.call() {
                    let mut models = Vec::new();
                    if let Ok(body) = alt_resp.into_string() {
                        if let Ok(val) = serde_json::from_str::<Value>(&body) {
                            if let Some(items) = val.get("models").and_then(|m| m.as_array()) {
                                for item in items {
                                    if let Some(name) = item.get("name").and_then(|n| n.as_str()) {
                                        models.push(name.to_string());
                                    }
                                }
                            }
                        }
                    }
                    return GatewayProbeResult {
                        reachable: true,
                        base_url: clean_base.to_string(),
                        status: 200,
                        models,
                        latency_ms,
                        error: None,
                    };
                }
            }

            GatewayProbeResult {
                reachable: false,
                base_url: clean_base.to_string(),
                status: 0,
                models: Vec::new(),
                latency_ms,
                error: Some(t.to_string()),
            }
        }
    }
}

/// Retrieves list of available models from the target gateway.
pub fn list_models(base_url: &str, api_key: Option<&str>) -> Result<Vec<String>, String> {
    let probe = probe_gateway(base_url, api_key);
    if !probe.reachable {
        return Err(probe.error.unwrap_or_else(|| "Target endpoint unreachable".into()));
    }
    if !probe.models.is_empty() {
        return Ok(probe.models);
    }
    if let Some(err) = probe.error {
        return Err(err);
    }
    Ok(Vec::new())
}

/// Dispatches a chat completion call according to standard OpenAI /chat/completions wire format.
pub fn chat_completion(
    base_url: &str,
    api_key: Option<&str>,
    model: &str,
    messages: &[ChatMessage],
    max_tokens: Option<u32>,
    temperature: Option<f32>,
) -> Result<String, String> {
    let clean_base = base_url.trim().trim_end_matches('/');
    let completions_url = if clean_base.ends_with("/v1") {
        format!("{clean_base}/chat/completions")
    } else {
        format!("{clean_base}/v1/chat/completions")
    };

    let agent = http_agent(CHAT_TIMEOUT);
    let mut req = agent.post(&completions_url).set("Content-Type", "application/json");
    if let Some(key) = api_key.filter(|k| !k.trim().is_empty()) {
        req = req.set("Authorization", &format!("Bearer {}", key.trim()));
    }

    let body_obj = json!({
        "model": model,
        "messages": messages,
        "max_tokens": max_tokens.unwrap_or(2048),
        "temperature": temperature.unwrap_or(0.7),
    });

    let body_str = body_obj.to_string();
    let resp = req.send_string(&body_str).map_err(|e| match e {
        ureq::Error::Status(code, resp) => {
            let body = resp.into_string().unwrap_or_default();
            format!("API error (HTTP {code}): {body}")
        }
        ureq::Error::Transport(t) => format!("Network transport error: {t}"),
    })?;

    let resp_str = resp.into_string().map_err(|e| format!("Failed to read response: {e}"))?;
    let json_val: Value = serde_json::from_str(&resp_str)
        .map_err(|e| format!("Invalid JSON received from LLM endpoint: {e}"))?;

    // Standard OpenAI response parsing: choices[0].message.content
    if let Some(choices) = json_val.get("choices").and_then(|c| c.as_array()) {
        if let Some(first) = choices.first() {
            if let Some(msg) = first.get("message") {
                if let Some(content) = msg.get("content").and_then(|c| c.as_str()) {
                    let trimmed = content.trim();
                    if !trimmed.is_empty() {
                        return Ok(trimmed.to_string());
                    }
                }
                // Fallback for reasoning models where content might be blank but reasoning is populated
                if let Some(reasoning) = msg.get("reasoning").and_then(|r| r.as_str()) {
                    let trimmed = reasoning.trim();
                    if !trimmed.is_empty() {
                        return Ok(trimmed.to_string());
                    }
                }
            }
        }
    }

    // Direct error field parsing if API returned 200 with an error object
    if let Some(err) = json_val.get("error").and_then(|e| e.get("message")).and_then(|m| m.as_str()) {
        return Err(format!("Model gateway error: {err}"));
    }

    Err(format!("Empty or unrecognized response structure from gateway: {resp_str}"))
}

// ---------------------------------------------------------------------------
// Tauri Commands
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn openapi_probe(
    base_url: Option<String>,
    api_key: Option<String>,
) -> Result<GatewayProbeResult, String> {
    let config = resolve_config(base_url.as_deref(), api_key.as_deref(), None);
    tauri::async_runtime::spawn_blocking(move || {
        Ok(probe_gateway(&config.base_url, config.api_key.as_deref()))
    })
    .await
    .map_err(|e| format!("Task join error: {e}"))?
}

#[tauri::command]
pub async fn openapi_list_models(
    base_url: Option<String>,
    api_key: Option<String>,
) -> Result<Vec<String>, String> {
    let config = resolve_config(base_url.as_deref(), api_key.as_deref(), None);
    tauri::async_runtime::spawn_blocking(move || {
        list_models(&config.base_url, config.api_key.as_deref())
    })
    .await
    .map_err(|e| format!("Task join error: {e}"))?
}

#[tauri::command]
pub async fn openapi_chat(
    base_url: Option<String>,
    api_key: Option<String>,
    model: Option<String>,
    system: Option<String>,
    user: String,
    max_tokens: Option<u32>,
) -> Result<String, String> {
    let config = resolve_config(base_url.as_deref(), api_key.as_deref(), model.as_deref());
    let effective_model = config.default_model.clone().unwrap_or_else(|| "default".to_string());

    let mut messages = Vec::new();
    if let Some(sys) = system.filter(|s| !s.trim().is_empty()) {
        messages.push(ChatMessage {
            role: "system".into(),
            content: sys,
        });
    }
    messages.push(ChatMessage {
        role: "user".into(),
        content: user,
    });

    tauri::async_runtime::spawn_blocking(move || {
        chat_completion(
            &config.base_url,
            config.api_key.as_deref(),
            &effective_model,
            &messages,
            max_tokens,
            Some(0.7),
        )
    })
    .await
    .map_err(|e| format!("Task join error: {e}"))?
}

#[tauri::command]
pub async fn openapi_get_config() -> Result<OpenApiConfig, String> {
    Ok(resolve_config(None, None, None))
}

#[tauri::command]
pub async fn openapi_save_config(config: OpenApiConfig) -> Result<(), String> {
    save_config(&config)
}
