use std::{
    env, fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use reqwest::redirect::Policy;
use serde::Deserialize;
use shieldplus_contracts::{
    ai::{
        AssistantIntentProposal, AssistantLanguage, AssistantTurn, OllamaCloudState,
        OllamaDiscoveryStatus, OllamaInstallState, OllamaModelCompatibility, OllamaModelInfo,
        OllamaPullProgress, OllamaPullRequest,
    },
    scan::{ApiError, ApiErrorCode},
};
use shieldplus_windows::fs::query_disk_space;

use crate::assistant::{
    format_recent_messages, parse_model_tool_proposal, propose_action_tool_schema,
};

pub const DEFAULT_OLLAMA_ENDPOINT: &str = "http://127.0.0.1:11434";
const MIN_PULL_DISK_FREE_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const MAX_LINE_BUFFER_BYTES: usize = 1024 * 1024;
const HEAVY_MODEL_BYTES_THRESHOLD: u64 = 5_400_000_000;

pub struct ChatStreamParams<'a> {
    pub endpoint: &'a str,
    pub model: &'a str,
    pub user_message: &'a str,
    pub language: AssistantLanguage,
    pub max_context_tokens: u32,
    pub allow_tools: bool,
    pub disable_thinking: bool,
    pub recent_turns: &'a [AssistantTurn],
    pub cancel: &'a Arc<AtomicBool>,
}

pub struct ChatStreamOutcome {
    pub full_text: String,
    pub proposed_action: Option<AssistantIntentProposal>,
    pub latency_ms: u64,
}

#[derive(Debug, Deserialize)]
struct VersionResp {
    version: String,
}

#[derive(Debug, Deserialize)]
struct TagsResp {
    #[serde(default)]
    models: Vec<TagEntry>,
}

#[derive(Debug, Deserialize)]
struct TagEntry {
    name: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    remote_host: Option<String>,
    #[serde(default)]
    details: Option<TagDetails>,
    #[serde(default)]
    capabilities: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct TagDetails {
    #[serde(default)]
    parameter_size: Option<String>,
    #[serde(default)]
    quantization_level: Option<String>,
    #[serde(default)]
    family: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PsResp {
    #[serde(default)]
    models: Vec<PsEntry>,
}

#[derive(Debug, Deserialize)]
struct PsEntry {
    name: String,
}

#[derive(Debug, Deserialize)]
struct ShowResp {
    #[serde(default)]
    capabilities: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct PullChunk {
    #[serde(default)]
    status: String,
    #[serde(default)]
    completed: u64,
    #[serde(default)]
    total: u64,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ChatChunk {
    #[serde(default)]
    message: Option<ChatMessageChunk>,
    #[serde(default)]
    done: bool,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ChatMessageChunk {
    #[serde(default)]
    content: String,
    #[serde(default)]
    tool_calls: Vec<OllamaToolCall>,
}

#[derive(Debug, Deserialize)]
struct OllamaToolCall {
    function: OllamaToolFunction,
}

#[derive(Debug, Deserialize)]
struct OllamaToolFunction {
    name: String,
    arguments: serde_json::Value,
}

/// Resolves Ollama's HTTP endpoint and rejects non-loopback targets to prevent SSRF (`E11-F07`, `E14-F04`).
///
/// # Errors
/// Returns `ApiError::InvalidInput` if a custom endpoint points outside loopback hosts.
pub fn resolve_loopback_endpoint(override_url: Option<&str>) -> Result<String, ApiError> {
    let env_host = env::var("OLLAMA_HOST").ok();
    let candidate = override_url
        .or(env_host.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_OLLAMA_ENDPOINT);

    let normalized = if candidate.starts_with("http://") || candidate.starts_with("https://") {
        candidate.trim_end_matches('/').to_owned()
    } else {
        format!("http://{}", candidate.trim_end_matches('/'))
    };

    let url = reqwest::Url::parse(&normalized).map_err(|e| ApiError {
        code: ApiErrorCode::InvalidInput,
        message: format!("Malformed Ollama endpoint URL: {e}"),
    })?;
    if url.scheme() != "http" || !url.username().is_empty() || url.password().is_some() {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Ollama integration strictly requires plain HTTP loopback without embedded credentials."
                .to_owned(),
        });
    }
    let Some(host) = url.host_str() else {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Ollama endpoint missing host.".to_owned(),
        });
    };
    let is_loopback = matches!(host, "127.0.0.1" | "localhost" | "::1" | "[::1]");
    if !is_loopback {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: format!("Rejected non-loopback AI host '{host}' to prevent SSRF."),
        });
    }
    Ok(normalized)
}

fn build_loopback_client(timeout: Duration) -> Result<reqwest::Client, ApiError> {
    reqwest::Client::builder()
        .no_proxy()
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(2))
        .timeout(timeout)
        .build()
        .map_err(|e| ApiError {
            code: ApiErrorCode::Internal,
            message: format!("Failed constructing local HTTP client: {e}"),
        })
}

fn build_stream_client(read_timeout: Duration) -> Result<reqwest::Client, ApiError> {
    reqwest::Client::builder()
        .no_proxy()
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(3))
        .read_timeout(read_timeout)
        .build()
        .map_err(|e| ApiError {
            code: ApiErrorCode::Internal,
            message: format!("Failed constructing local streaming HTTP client: {e}"),
        })
}

#[must_use]
fn find_ollama_binary() -> Option<String> {
    if let Some(paths) = env::var_os("PATH") {
        for dir in env::split_paths(&paths) {
            let exe = dir.join("ollama.exe");
            if exe.is_file() {
                return Some(exe.to_string_lossy().into_owned());
            }
        }
    }
    let candidates = [
        env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|p| p.join(r"Programs\Ollama\ollama.exe")),
        Some(PathBuf::from(r"C:\Program Files\Ollama\ollama.exe")),
    ];
    for candidate in candidates.into_iter().flatten() {
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().into_owned());
        }
    }
    None
}

/// Discovers native Ollama runtime, local/cloud models, loaded models, and tool capabilities (`E10-F01`..`E10-F05`).
pub async fn discover_ollama_at(endpoint: &str, cloud_enabled: bool) -> OllamaDiscoveryStatus {
    let binary_path = find_ollama_binary();
    let models_dir_override = env::var("OLLAMA_MODELS")
        .ok()
        .filter(|s| !s.trim().is_empty());

    let Ok(client) = build_loopback_client(Duration::from_secs(4)) else {
        return missing_status(
            endpoint,
            binary_path,
            models_dir_override,
            cloud_enabled,
            Some("Failed initializing loopback HTTP client.".to_owned()),
        );
    };

    let Some(version) = probe_version(&client, endpoint).await else {
        return installed_or_missing_status(
            endpoint,
            binary_path,
            models_dir_override,
            cloud_enabled,
            Some("Ollama loopback unreachable or returned non-success status.".to_owned()),
        );
    };

    let (loaded_models, local_models, cloud_models) =
        collect_ollama_models(&client, endpoint).await;
    let recommended = pick_recommended_model(&local_models);
    let active_model = loaded_models
        .iter()
        .find(|n| local_models.iter().any(|m| &m.name == *n))
        .cloned()
        .or_else(|| {
            local_models
                .iter()
                .find(|m| m.name == recommended)
                .map(|m| m.name.clone())
        })
        .or_else(|| local_models.first().map(|m| m.name.clone()));
    let cloud_state = if cloud_enabled {
        OllamaCloudState::EnabledUnverified
    } else {
        OllamaCloudState::DisabledByUser
    };

    OllamaDiscoveryStatus {
        endpoint: endpoint.to_owned(),
        install_state: OllamaInstallState::Healthy,
        version: Some(version),
        binary_path,
        models_dir_override,
        recommended_default_model: recommended,
        active_model,
        loaded_models,
        local_models,
        cloud_models,
        cloud_enabled,
        cloud_state,
        cloud_guidance: (!cloud_enabled).then(|| {
            "Local models work without sign-in. Enable Cloud chat opt-in only if you want remote cloud guidance."
                .to_owned()
        }),
        last_error: None,
    }
}

async fn probe_version(client: &reqwest::Client, endpoint: &str) -> Option<String> {
    let resp = client
        .get(format!("{endpoint}/api/version"))
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    resp.json::<VersionResp>().await.ok().map(|v| v.version)
}

async fn collect_ollama_models(
    client: &reqwest::Client,
    endpoint: &str,
) -> (Vec<String>, Vec<OllamaModelInfo>, Vec<OllamaModelInfo>) {
    let tags: TagsResp = match client.get(format!("{endpoint}/api/tags")).send().await {
        Ok(r) if r.status().is_success() => {
            r.json().await.unwrap_or(TagsResp { models: Vec::new() })
        }
        _ => TagsResp { models: Vec::new() },
    };
    let ps: PsResp = match client.get(format!("{endpoint}/api/ps")).send().await {
        Ok(r) if r.status().is_success() => r.json().await.unwrap_or(PsResp { models: Vec::new() }),
        _ => PsResp { models: Vec::new() },
    };
    let loaded_models: Vec<String> = ps.models.into_iter().map(|m| m.name).collect();

    let mut local_models = Vec::new();
    let mut cloud_models = Vec::new();
    let mut probed_show = 0_usize;
    for tag in tags.models {
        let is_cloud = tag.remote_host.is_some()
            || tag.name.ends_with(":cloud")
            || tag.name.contains("-cloud");
        let is_priority_local = !is_cloud
            && (loaded_models.iter().any(|l| l == &tag.name)
                || tag.name.starts_with("gemma4")
                || tag.size <= HEAVY_MODEL_BYTES_THRESHOLD);
        let capabilities = if !tag.capabilities.is_empty() {
            tag.capabilities
        } else if is_priority_local && probed_show < 4 {
            probed_show += 1;
            probe_show_capabilities(client, endpoint, &tag.name).await
        } else {
            Vec::new()
        };
        let (compatibility, compatibility_note) =
            classify_compatibility(tag.size, is_cloud, &capabilities);
        let info = OllamaModelInfo {
            recommended_for_rtx2060: !is_cloud
                && (tag.name.starts_with("gemma4:e2b")
                    || (tag.size <= HEAVY_MODEL_BYTES_THRESHOLD
                        && capabilities.iter().any(|c| c == "tools"))),
            name: tag.name,
            size_bytes: tag.size,
            parameter_size: tag.details.as_ref().and_then(|d| d.parameter_size.clone()),
            quantization_level: tag
                .details
                .as_ref()
                .and_then(|d| d.quantization_level.clone()),
            family: tag.details.as_ref().and_then(|d| d.family.clone()),
            is_cloud,
            remote_host: tag.remote_host,
            capabilities,
            compatibility,
            compatibility_note,
        };
        if is_cloud {
            cloud_models.push(info);
        } else {
            local_models.push(info);
        }
    }
    (loaded_models, local_models, cloud_models)
}

/// Probes `POST /api/show` for a single model's declared capabilities (best-effort, fast loopback).
pub async fn probe_model_capabilities(endpoint: &str, model: &str) -> Vec<String> {
    let Ok(client) = build_loopback_client(Duration::from_secs(2)) else {
        return Vec::new();
    };
    probe_show_capabilities(&client, endpoint, model).await
}

/// Determines whether Ollama `"think": false` should be sent so thinking models do not stall with hidden chain-of-thought.
#[must_use]
pub fn model_defaults_to_disable_thinking(model: &str, capabilities: &[String]) -> bool {
    if capabilities.iter().any(|c| c == "thinking") {
        return true;
    }
    if !capabilities.is_empty() {
        return false;
    }
    let lower = model.trim().to_ascii_lowercase();
    ["gemma4", "qwen3", "deepseek-r1", "qwq", "gpt-oss"]
        .iter()
        .any(|prefix| lower.contains(prefix))
}

async fn probe_show_capabilities(
    client: &reqwest::Client,
    endpoint: &str,
    model: &str,
) -> Vec<String> {
    let Ok(resp) = client
        .post(format!("{endpoint}/api/show"))
        .json(&serde_json::json!({ "model": model }))
        .send()
        .await
    else {
        return Vec::new();
    };
    if !resp.status().is_success() {
        return Vec::new();
    }
    resp.json::<ShowResp>()
        .await
        .map_or_else(|_| Vec::new(), |s| s.capabilities)
}

fn classify_compatibility(
    size_bytes: u64,
    is_cloud: bool,
    capabilities: &[String],
) -> (OllamaModelCompatibility, String) {
    if is_cloud {
        return (
            OllamaModelCompatibility::CloudOnly,
            "Cloud model — read-only chat guidance only (local host execution blocked).".to_owned(),
        );
    }
    if size_bytes > HEAVY_MODEL_BYTES_THRESHOLD {
        return (
            OllamaModelCompatibility::HeavyForHardwareWarning,
            "Exceeds ~5.4 GB and may exceed 6 GB RTX 2060 VRAM; prefer gemma4:e2b for fast response."
                .to_owned(),
        );
    }
    if !capabilities.is_empty() && !capabilities.iter().any(|c| c == "tools") {
        return (
            OllamaModelCompatibility::NoToolCallingWarning,
            "No Ollama tool capability reported; Action Assistant uses local deterministic intent parsing."
                .to_owned(),
        );
    }
    (
        OllamaModelCompatibility::Compatible,
        "Fits comfortably in local GPU/RAM and supports tool calling.".to_owned(),
    )
}

fn pick_recommended_model(local_models: &[OllamaModelInfo]) -> String {
    for preferred in ["gemma4:e2b", "gemma4:e4b"] {
        if let Some(m) = local_models.iter().find(|m| m.name == preferred) {
            return m.name.clone();
        }
    }
    local_models
        .iter()
        .find(|m| m.compatibility == OllamaModelCompatibility::Compatible)
        .or_else(|| local_models.first())
        .map_or_else(|| "gemma4:e2b".to_owned(), |m| m.name.clone())
}

fn installed_or_missing_status(
    endpoint: &str,
    binary_path: Option<String>,
    models_dir_override: Option<String>,
    cloud_enabled: bool,
    error: Option<String>,
) -> OllamaDiscoveryStatus {
    let install_state = if binary_path.is_some() {
        OllamaInstallState::InstalledNotRunning
    } else {
        OllamaInstallState::Missing
    };
    OllamaDiscoveryStatus {
        endpoint: endpoint.to_owned(),
        install_state,
        version: None,
        binary_path,
        models_dir_override,
        recommended_default_model: "gemma4:e2b".to_owned(),
        active_model: None,
        loaded_models: Vec::new(),
        local_models: Vec::new(),
        cloud_models: Vec::new(),
        cloud_enabled,
        cloud_state: if cloud_enabled {
            OllamaCloudState::EnabledUnverified
        } else {
            OllamaCloudState::DisabledByUser
        },
        cloud_guidance: None,
        last_error: error,
    }
}

fn missing_status(
    endpoint: &str,
    binary_path: Option<String>,
    models_dir_override: Option<String>,
    cloud_enabled: bool,
    error: Option<String>,
) -> OllamaDiscoveryStatus {
    installed_or_missing_status(
        endpoint,
        binary_path,
        models_dir_override,
        cloud_enabled,
        error,
    )
}

/// Validates an opt-in `/api/pull` request strictly before allocating network I/O (`E10-F03`).
///
/// # Errors
/// Returns `ApiError::InvalidInput` without consent, on bad characters, or insufficient disk margin.
pub fn validate_pull_request(req: &OllamaPullRequest) -> Result<String, ApiError> {
    if !req.consented {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Explicit user consent is required before downloading any Ollama model."
                .to_owned(),
        });
    }
    let trimmed = req.model.trim();
    let valid_tag = !trimmed.is_empty()
        && trimmed.len() <= 96
        && !trimmed.contains("..")
        && trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'/' | b'-'));
    if !valid_tag {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Invalid Ollama model tag format.".to_owned(),
        });
    }
    let disk_probe = env::var_os("OLLAMA_MODELS")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .unwrap_or_else(|| PathBuf::from(r"C:\"));
    if let Some((_total, free)) = query_disk_space(&disk_probe)
        && free < MIN_PULL_DISK_FREE_BYTES
    {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Insufficient free disk space (minimum 2 GiB safety margin required)."
                .to_owned(),
        });
    }
    Ok(trimmed.to_owned())
}

/// Streams opt-in model pull progress NDJSON from Ollama (`E10-F03`).
///
/// # Errors
/// Returns `ApiError` on validation refusal, network error, cancellation, or malformed response.
pub async fn stream_pull_model_at(
    endpoint: &str,
    req: &OllamaPullRequest,
    cancel: &Arc<AtomicBool>,
    mut on_progress: impl FnMut(OllamaPullProgress),
) -> Result<(), ApiError> {
    let model = validate_pull_request(req)?;
    let client = build_loopback_client(Duration::from_secs(600))?;
    let mut resp = client
        .post(format!("{endpoint}/api/pull"))
        .json(&serde_json::json!({ "model": model, "stream": true }))
        .send()
        .await
        .map_err(|e| ApiError {
            code: ApiErrorCode::Internal,
            message: format!("Failed starting Ollama pull: {e}"),
        })?;
    if !resp.status().is_success() {
        return Err(ApiError {
            code: ApiErrorCode::Internal,
            message: format!("Ollama pull returned HTTP {}", resp.status()),
        });
    }

    let mut line_buf = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| ApiError {
        code: ApiErrorCode::Internal,
        message: format!("Stream interrupted during Ollama pull: {e}"),
    })? {
        if cancel.load(Ordering::Relaxed) {
            return Err(ApiError {
                code: ApiErrorCode::InvalidState,
                message: "Model download cancelled.".to_owned(),
            });
        }
        append_bounded_bytes(&mut line_buf, &chunk)?;
        while let Some(pos) = line_buf.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = line_buf.drain(..=pos).collect();
            let text = String::from_utf8_lossy(&line).trim().to_owned();
            if text.is_empty() {
                continue;
            }
            if let Ok(parsed) = serde_json::from_str::<PullChunk>(&text) {
                let done = parsed.status == "success";
                if let Some(ref err_msg) = parsed.error {
                    on_progress(OllamaPullProgress {
                        model: model.clone(),
                        status: "error".to_owned(),
                        completed_bytes: parsed.completed,
                        total_bytes: parsed.total,
                        done: true,
                        error: Some(err_msg.clone()),
                    });
                    return Err(ApiError {
                        code: ApiErrorCode::Internal,
                        message: err_msg.clone(),
                    });
                }
                on_progress(OllamaPullProgress {
                    model: model.clone(),
                    status: parsed.status,
                    completed_bytes: parsed.completed,
                    total_bytes: parsed.total,
                    done,
                    error: None,
                });
            }
        }
    }
    Ok(())
}

/// Probes optional Ollama Cloud chat reachability and `ollama signin` auth state cleanly (`E10-F04`).
pub async fn probe_cloud_model_at(
    endpoint: &str,
    model: &str,
    allow_cloud: bool,
) -> (OllamaCloudState, String) {
    if !allow_cloud {
        return (
            OllamaCloudState::DisabledByUser,
            "Cloud AI mode is disabled by user setting.".to_owned(),
        );
    }
    let Ok(client) = build_loopback_client(Duration::from_secs(10)) else {
        return (
            OllamaCloudState::Error,
            "Failed building loopback probe client.".to_owned(),
        );
    };
    let res = client
        .post(format!("{endpoint}/api/chat"))
        .json(&serde_json::json!({
            "model": model,
            "stream": false,
            "messages": [{"role": "user", "content": "Reply OK"}],
            "options": { "num_predict": 4 }
        }))
        .send()
        .await;

    match res {
        Ok(resp) if resp.status().is_success() => (
            OllamaCloudState::AvailableChatOnly,
            "Cloud model reachable for chat & guidance (local host mutations stay blocked)."
                .to_owned(),
        ),
        Ok(resp) => {
            let status_u16 = resp.status().as_u16();
            let text = resp.text().await.unwrap_or_default();
            let lower = text.to_ascii_lowercase();
            if matches!(status_u16, 401 | 403)
                || lower.contains("signin")
                || lower.contains("unauthorized")
            {
                (
                    OllamaCloudState::AuthRequired,
                    "Sign-in required for Ollama Cloud models. Run 'ollama signin' in PowerShell if you choose to enable Cloud chat."
                        .to_owned(),
                )
            } else {
                (
                    OllamaCloudState::Error,
                    format!("Cloud probe returned HTTP {status_u16}: {text}"),
                )
            }
        }
        Err(err) => (
            OllamaCloudState::Error,
            format!("Cloud probe failed: {err}"),
        ),
    }
}

async fn post_chat_attempt(
    client: &reqwest::Client,
    url: &str,
    model: &str,
    messages: &[serde_json::Value],
    clamped_ctx: u32,
    use_tools: bool,
    disable_think: bool,
) -> Result<reqwest::Response, ApiError> {
    let mut body = serde_json::json!({
        "model": model,
        "stream": true,
        "keep_alive": "10m",
        "messages": messages,
        "options": {
            "num_ctx": clamped_ctx,
            "num_predict": 512,
            "temperature": 0.2
        }
    });
    if use_tools {
        body["tools"] = propose_action_tool_schema();
    }
    if disable_think {
        body["think"] = serde_json::Value::Bool(false);
    }
    client
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| ApiError {
            code: ApiErrorCode::EngineUnavailable,
            message: format!("Ollama chat connection failed: {e}"),
        })
}

/// Preloads a local Ollama model into GPU/RAM without generating tokens (`E18-F03`).
///
/// # Errors
/// Returns `ApiError` when the endpoint fails SSRF loopback validation or HTTP fails.
pub async fn warm_ollama_model_at(endpoint: &str, model: &str) -> Result<(), ApiError> {
    let trimmed_model = model.trim();
    if trimmed_model.is_empty()
        || trimmed_model.ends_with(":cloud")
        || trimmed_model.ends_with("-cloud")
    {
        return Ok(());
    }
    let validated = resolve_loopback_endpoint(Some(endpoint))?;
    let client = build_loopback_client(Duration::from_secs(120))?;
    let resp = client
        .post(format!("{validated}/api/chat"))
        .json(&serde_json::json!({
            "model": trimmed_model,
            "stream": false,
            "keep_alive": "10m",
            "messages": []
        }))
        .send()
        .await
        .map_err(|e| ApiError {
            code: ApiErrorCode::EngineUnavailable,
            message: format!("Ollama warmup failed: {e}"),
        })?;
    if !resp.status().is_success() {
        return Err(ApiError {
            code: ApiErrorCode::Internal,
            message: format!("Ollama warmup returned HTTP {}", resp.status()),
        });
    }
    Ok(())
}

/// Streams a bounded `POST /api/chat` response with tool-calling support and cancellation (`E10-F05`, `E10-F06`).
///
/// # Errors
/// Returns `ApiError` on connection loss, timeout, cancellation, or malformed server stream.
pub async fn stream_ollama_chat_at(
    params: &ChatStreamParams<'_>,
    mut on_delta: impl FnMut(&str),
) -> Result<ChatStreamOutcome, ApiError> {
    let started = Instant::now();
    let client = build_stream_client(Duration::from_secs(150))?;
    let clamped_ctx = params.max_context_tokens.clamp(2048, 4096);
    let messages =
        format_recent_messages(params.recent_turns, params.user_message, params.language);

    let url = format!("{}/api/chat", params.endpoint);
    let mut resp = post_chat_attempt(
        &client,
        &url,
        params.model,
        &messages,
        clamped_ctx,
        params.allow_tools,
        params.disable_thinking,
    )
    .await?;

    // Automatic staged fallback on HTTP 400: preserve `think: false` while dropping `tools` first.
    if resp.status().as_u16() == 400 && params.allow_tools {
        let _ = resp.text().await;
        resp = post_chat_attempt(
            &client,
            &url,
            params.model,
            &messages,
            clamped_ctx,
            false,
            params.disable_thinking,
        )
        .await?;
    }
    if resp.status().as_u16() == 400 && params.disable_thinking {
        let _ = resp.text().await;
        resp = post_chat_attempt(
            &client,
            &url,
            params.model,
            &messages,
            clamped_ctx,
            false,
            false,
        )
        .await?;
    }

    if !resp.status().is_success() {
        let code = resp.status().as_u16();
        let detail = resp.text().await.unwrap_or_default();
        return Err(ApiError {
            code: if matches!(code, 401 | 403) {
                ApiErrorCode::Unauthorized
            } else {
                ApiErrorCode::Internal
            },
            message: format!("Ollama returned HTTP {code}: {detail}"),
        });
    }

    let mut line_buf = Vec::new();
    let mut full_text = String::new();
    let mut proposed_action = None;

    while let Some(chunk) = resp.chunk().await.map_err(|e| ApiError {
        code: ApiErrorCode::Internal,
        message: format!("Ollama stream interrupted: {e}"),
    })? {
        if params.cancel.load(Ordering::Relaxed) {
            return Err(ApiError {
                code: ApiErrorCode::InvalidState,
                message: "AI response cancelled by user.".to_owned(),
            });
        }
        append_bounded_bytes(&mut line_buf, &chunk)?;
        while let Some(pos) = line_buf.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = line_buf.drain(..=pos).collect();
            process_ndjson_line(&line, &mut full_text, &mut proposed_action, &mut on_delta)?;
        }
    }
    if !line_buf.is_empty() {
        process_ndjson_line(
            &line_buf,
            &mut full_text,
            &mut proposed_action,
            &mut on_delta,
        )?;
    }

    let latency_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    Ok(ChatStreamOutcome {
        full_text,
        proposed_action,
        latency_ms,
    })
}

fn process_ndjson_line(
    line: &[u8],
    full_text: &mut String,
    proposed_action: &mut Option<AssistantIntentProposal>,
    on_delta: &mut impl FnMut(&str),
) -> Result<(), ApiError> {
    let trimmed = String::from_utf8_lossy(line).trim().to_owned();
    if trimmed.is_empty() {
        return Ok(());
    }
    let chunk: ChatChunk = serde_json::from_str(&trimmed).map_err(|e| ApiError {
        code: ApiErrorCode::InvalidInput,
        message: format!("Malformed Ollama NDJSON frame: {e}"),
    })?;
    if let Some(err) = chunk.error {
        return Err(ApiError {
            code: ApiErrorCode::Internal,
            message: err,
        });
    }
    if let Some(msg) = chunk.message {
        if !msg.content.is_empty() {
            full_text.push_str(&msg.content);
            on_delta(&msg.content);
        }
        for call in msg.tool_calls {
            if call.function.name == "propose_shieldplus_action" && proposed_action.is_none() {
                let parsed_args = match &call.function.arguments {
                    serde_json::Value::String(s) => serde_json::from_str(s).ok(),
                    val => Some(val.clone()),
                };
                if let Some(args) = parsed_args
                    && let Ok(prop) = parse_model_tool_proposal(&args)
                {
                    *proposed_action = Some(prop);
                }
            }
        }
    }
    let _ = chunk.done;
    Ok(())
}

fn append_bounded_bytes(buf: &mut Vec<u8>, chunk: &[u8]) -> Result<(), ApiError> {
    if buf.len().saturating_add(chunk.len()) > MAX_LINE_BUFFER_BYTES {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Ollama response frame exceeded 1 MiB safety buffer.".to_owned(),
        });
    }
    buf.extend_from_slice(chunk);
    Ok(())
}

/// Ensures `OLLAMA_MODELS` metadata check helper remains clean in offline filesystem lookups if needed.
#[allow(dead_code)]
fn _check_dir(p: &PathBuf) -> bool {
    fs::metadata(p).is_ok_and(|m| m.is_dir())
}
