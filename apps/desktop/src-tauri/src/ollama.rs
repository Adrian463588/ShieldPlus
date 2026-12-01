use std::{path::PathBuf, sync::Mutex, time::Duration};

use reqwest::{Client, Response, StatusCode, redirect::Policy};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use shieldplus_contracts::scan::{ApiError, ApiErrorCode};
use tauri::{State, ipc::Channel};
use tokio::sync::oneshot;
use uuid::Uuid;

const BASE: &str = "http://127.0.0.1:11434";
const INVENTORY_LIMIT: usize = 512 * 1024;
const STREAM_LIMIT: usize = 256 * 1024;
const MESSAGE_LIMIT: usize = 4096;

pub struct Ollama {
    client: Result<Client, reqwest::Error>,
    active: Mutex<Option<(Uuid, oneshot::Sender<()>)>>,
}

impl Ollama {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .no_proxy()
                .redirect(Policy::none())
                .connect_timeout(Duration::from_secs(2))
                .read_timeout(Duration::from_secs(120))
                .timeout(Duration::from_secs(180))
                .build(),
            active: Mutex::new(None),
        }
    }

    fn client(&self) -> Result<&Client, ApiError> {
        self.client.as_ref().map_err(|_| {
            error(
                ApiErrorCode::Internal,
                "Could not initialize the Ollama connection.",
            )
        })
    }

    async fn get<T: DeserializeOwned>(&self, endpoint: &str) -> Result<T, ApiError> {
        let mut response = checked(
            self.client()?
                .get(format!("{BASE}{endpoint}"))
                .timeout(Duration::from_secs(4))
                .send()
                .await,
        )?;
        let mut bytes = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|reason| network_error(&reason))?
        {
            if bytes.len() + chunk.len() > INVENTORY_LIMIT {
                return Err(invalid_response());
            }
            bytes.extend_from_slice(&chunk);
        }
        serde_json::from_slice(&bytes).map_err(|_| invalid_response())
    }
}

fn error(code: ApiErrorCode, message: &str) -> ApiError {
    ApiError {
        code,
        message: message.into(),
    }
}

fn invalid_response() -> ApiError {
    error(
        ApiErrorCode::InvalidState,
        "Ollama returned an invalid or oversized response.",
    )
}

fn network_error(reason: &reqwest::Error) -> ApiError {
    if reason.is_timeout() {
        error(ApiErrorCode::Timeout, "Ollama did not respond in time.")
    } else {
        error(
            ApiErrorCode::EngineUnavailable,
            "Could not reach Ollama on this device.",
        )
    }
}

fn checked(result: Result<Response, reqwest::Error>) -> Result<Response, ApiError> {
    let response = result.map_err(|reason| network_error(&reason))?;
    match response.status() {
        status if status.is_success() => Ok(response),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(error(
            ApiErrorCode::Unauthorized,
            "Ollama denied access. Check your account in Ollama.",
        )),
        StatusCode::TOO_MANY_REQUESTS => Err(error(
            ApiErrorCode::Busy,
            "Ollama is at its usage limit. Try again later.",
        )),
        StatusCode::NOT_FOUND => Err(error(
            ApiErrorCode::InvalidInput,
            "The Ollama endpoint or selected model is unavailable.",
        )),
        _ => Err(error(
            ApiErrorCode::EngineUnavailable,
            "Ollama could not complete the request.",
        )),
    }
}

#[derive(Deserialize)]
struct Version {
    version: String,
}

#[derive(Deserialize)]
struct Tags {
    models: Vec<Model>,
}

#[derive(Default, Deserialize)]
struct Details {
    #[serde(default)]
    format: String,
    quantization_level: Option<String>,
}

#[derive(Deserialize)]
struct Model {
    name: String,
    size: u64,
    #[serde(default)]
    details: Details,
    remote_host: Option<String>,
    #[serde(rename = "remote_model")]
    remote_name: Option<String>,
    #[serde(default)]
    capabilities: Vec<String>,
}

impl Model {
    fn is_local(&self) -> bool {
        self.size > 0
            && self.details.format.eq_ignore_ascii_case("gguf")
            && self.remote_host.is_none()
            && self.remote_name.is_none()
            && !self.name.to_ascii_lowercase().ends_with(":cloud")
            && !self.name.to_ascii_lowercase().ends_with("-cloud")
    }

    fn is_official_cloud(&self) -> bool {
        self.remote_name
            .as_ref()
            .is_some_and(|name| !name.is_empty())
            && self
                .remote_host
                .as_deref()
                .is_some_and(|host| matches!(host, "https://ollama.com:443" | "https://ollama.com"))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ModelSummary {
    name: String,
    size: u64,
    quantization: Option<String>,
    cloud: bool,
    supports_tools: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inventory {
    version: Option<String>,
    installation_detected: bool,
    models: Vec<ModelSummary>,
}

#[tauri::command]
pub async fn get_ollama_inventory(ollama: State<'_, Ollama>) -> Result<Inventory, ApiError> {
    let version = match ollama.get::<Version>("/api/version").await {
        Ok(version) => version.version,
        Err(reason)
            if matches!(
                reason.code,
                ApiErrorCode::EngineUnavailable | ApiErrorCode::Timeout
            ) =>
        {
            let installation_detected = ["LOCALAPPDATA", "ProgramFiles"]
                .iter()
                .filter_map(std::env::var_os)
                .map(PathBuf::from)
                .any(|base| {
                    base.join("Programs/Ollama/ollama.exe").is_file()
                        || base.join("Ollama/ollama.exe").is_file()
                });
            return Ok(Inventory {
                version: None,
                installation_detected,
                models: Vec::new(),
            });
        }
        Err(reason) => return Err(reason),
    };
    let tags = ollama.get::<Tags>("/api/tags").await?;
    let models = tags
        .models
        .into_iter()
        .filter_map(|model| {
            let cloud = model.is_official_cloud();
            (cloud || model.is_local()).then(|| ModelSummary {
                name: model.name,
                size: model.size,
                quantization: model.details.quantization_level,
                cloud,
                supports_tools: !cloud && model.capabilities.iter().any(|value| value == "tools"),
            })
        })
        .collect();
    Ok(Inventory {
        version: Some(version),
        installation_detected: true,
        models,
    })
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    QuickScan,
    FullScan,
    SmartScan,
    CustomScan,
    ScanStatus,
    LastReport,
    Cleanup,
    Storage,
    Definitions,
    WindowsUpdates,
    Drivers,
    DeviceHealth,
}

fn shortcut(prompt: &str) -> Option<Action> {
    let normalized = prompt
        .trim()
        .trim_end_matches(['.', '?', '!'])
        .to_lowercase();
    Some(match normalized.as_str() {
        "quick scan" | "run a quick scan" | "lakukan quick scan" => Action::QuickScan,
        "full scan" | "full system scan" | "full scan laptop saya" => Action::FullScan,
        "smart scan" | "jalankan smart scan" => Action::SmartScan,
        "custom scan" | "scan a folder" | "pindai folder" => Action::CustomScan,
        "scan status" | "cancel scan" | "hentikan scanning" | "status pemindaian" => {
            Action::ScanStatus
        }
        "latest scan report" | "hasil scan terakhir" | "bagaimana hasil scan terakhir" => {
            Action::LastReport
        }
        "cleanup preview" | "clean junk files" | "bersihkan file sampah" => Action::Cleanup,
        "storage analysis" | "analisis penyimpanan" | "optimalkan penyimpanan saya" => {
            Action::Storage
        }
        "update signatures" | "update database antivirus" => Action::Definitions,
        "check windows updates" | "cek update windows" => Action::WindowsUpdates,
        "driver inventory" | "cek driver yang tersedia" => Action::Drivers,
        "device health" | "apakah komputer saya aman" => Action::DeviceHealth,
        _ => return None,
    })
}

#[tauri::command]
pub fn assistant_shortcut(prompt: &str) -> Option<Action> {
    (prompt.len() <= MESSAGE_LIMIT)
        .then(|| shortcut(prompt))
        .flatten()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Proposal {
    action: Action,
}

fn parse_action(value: Value) -> Option<Action> {
    serde_json::from_value::<Proposal>(value)
        .ok()
        .map(|proposal| proposal.action)
}

#[derive(Deserialize)]
struct ToolCall {
    function: ToolFunction,
}

#[derive(Deserialize)]
struct ToolFunction {
    name: String,
    arguments: Value,
}

#[derive(Deserialize, Default)]
struct Message {
    #[serde(default)]
    content: String,
    #[serde(default)]
    tool_calls: Vec<ToolCall>,
}

#[derive(Deserialize)]
struct Frame {
    #[serde(default)]
    message: Message,
    done: bool,
    error: Option<String>,
}

fn parse_frame(bytes: &[u8]) -> Result<Frame, ApiError> {
    let frame: Frame = serde_json::from_slice(bytes).map_err(|_| invalid_response())?;
    if frame.error.is_some() {
        return Err(invalid_response());
    }
    Ok(frame)
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "type", content = "value")]
pub enum ChatEvent {
    Text(String),
    Proposal(Action),
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    User,
    Assistant,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ChatMessage {
    role: Role,
    content: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChatRequest {
    id: Uuid,
    model: String,
    cloud_consent: bool,
    messages: Vec<ChatMessage>,
}

fn propose_tool() -> Value {
    json!({"type":"function","function":{
        "name":"propose_shieldplus_action",
        "description":"Propose one ShieldPlus action for the user to review. This function performs no operation. Custom files and destructive changes must be reviewed in the app.",
        "parameters":{"type":"object","additionalProperties":false,"required":["action"],"properties":{
            "action":{"type":"string","enum":["quickScan","fullScan","smartScan","customScan","scanStatus",
                "lastReport","cleanup","storage","definitions","windowsUpdates","drivers","deviceHealth"]}
        }}
    }})
}

async fn chat(
    ollama: &Ollama,
    request: ChatRequest,
    events: Channel<ChatEvent>,
) -> Result<(), ApiError> {
    let tags = ollama.get::<Tags>("/api/tags").await?;
    let Some(model) = tags
        .models
        .into_iter()
        .find(|model| model.name == request.model)
    else {
        return Err(error(
            ApiErrorCode::InvalidInput,
            "The selected Ollama model is no longer available.",
        ));
    };
    let cloud = model.is_official_cloud();
    if !(model.is_local() || (cloud && request.cloud_consent && request.messages.len() == 1)) {
        return Err(error(
            ApiErrorCode::Unauthorized,
            "This model needs an explicit cloud request or a supported local download.",
        ));
    }
    let tools_enabled = !cloud && model.capabilities.iter().any(|value| value == "tools");
    let mut body = json!({
        "model": model.name, "messages": request.messages, "stream": true,
        "options": {"num_ctx": 2048, "num_predict": 768}, "keep_alive": "30s"
    });
    if tools_enabled {
        body["tools"] = json!([propose_tool()]);
    }
    let response = checked(
        ollama
            .client()?
            .post(format!("{BASE}/api/chat"))
            .json(&body)
            .send()
            .await,
    )?;

    read_chat_stream(response, tools_enabled, &events).await
}

async fn read_chat_stream(
    mut response: Response,
    tools_enabled: bool,
    events: &Channel<ChatEvent>,
) -> Result<(), ApiError> {
    let mut bytes_read = 0;
    let mut pending = Vec::new();
    let mut calls = Vec::new();
    let mut has_text = false;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|reason| network_error(&reason))?
    {
        bytes_read += chunk.len();
        if bytes_read > STREAM_LIMIT {
            return Err(invalid_response());
        }
        pending.extend_from_slice(&chunk);
        let mut consumed = 0;
        for line in pending.split_inclusive(|byte| *byte == b'\n') {
            if !line.ends_with(b"\n") {
                break;
            }
            consumed += line.len();
            if line.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            let frame = parse_frame(line)?;
            if !frame.message.content.is_empty() {
                has_text = true;
                events
                    .send(ChatEvent::Text(frame.message.content))
                    .map_err(|_| {
                        error(
                            ApiErrorCode::InvalidState,
                            "The assistant panel disconnected.",
                        )
                    })?;
            }
            calls.extend(frame.message.tool_calls);
            if frame.done {
                let proposal = if tools_enabled && calls.len() == 1 {
                    calls
                        .pop()
                        .filter(|call| call.function.name == "propose_shieldplus_action")
                        .and_then(|call| parse_action(call.function.arguments))
                } else {
                    None
                };
                if let Some(action) = proposal {
                    events.send(ChatEvent::Proposal(action)).map_err(|_| {
                        error(
                            ApiErrorCode::InvalidState,
                            "The assistant panel disconnected.",
                        )
                    })?;
                } else if !has_text {
                    return Err(error(
                        ApiErrorCode::InvalidState,
                        "Ollama returned no usable reply.",
                    ));
                }
                return Ok(());
            }
        }
        pending.drain(..consumed);
    }
    Err(error(
        ApiErrorCode::InvalidState,
        "The Ollama stream ended before completion.",
    ))
}

#[tauri::command]
pub async fn chat_with_ollama(
    ollama: State<'_, Ollama>,
    request: ChatRequest,
    events: Channel<ChatEvent>,
) -> Result<bool, ApiError> {
    if request.model.len() > 256
        || request.messages.is_empty()
        || request.messages.len() > 9
        || request
            .messages
            .iter()
            .map(|entry| entry.content.len())
            .sum::<usize>()
            > MESSAGE_LIMIT
        || request.messages.iter().enumerate().any(|(index, entry)| {
            !matches!(
                (&entry.role, index % 2),
                (Role::User, 0) | (Role::Assistant, 1)
            ) || entry.content.trim().is_empty()
        })
        || !request
            .messages
            .last()
            .is_some_and(|entry| matches!(entry.role, Role::User))
    {
        return Err(error(
            ApiErrorCode::InvalidInput,
            "Choose a model and shorten the conversation.",
        ));
    }
    let (cancel, cancelled) = oneshot::channel();
    {
        let mut active = ollama.active.lock().map_err(|_| invalid_response())?;
        if active.is_some() {
            return Err(error(
                ApiErrorCode::Busy,
                "An assistant request is already running.",
            ));
        }
        *active = Some((request.id, cancel));
    }
    let result = tokio::select! {
        result = chat(&ollama, request, events) => result.map(|()| true),
        _ = cancelled => Ok(false),
    };
    ollama.active.lock().map_err(|_| invalid_response())?.take();
    result
}

#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // Tauri injects State by value.
pub fn cancel_ollama_chat(ollama: State<'_, Ollama>, id: Uuid) -> Result<bool, ApiError> {
    let mut active = ollama.active.lock().map_err(|_| invalid_response())?;
    if let Some((_, cancel)) = active.as_mut().filter(|(current, _)| *current == id) {
        // Keep the slot reserved until the chat future releases its request.
        let (replacement, _) = oneshot::channel();
        return Ok(std::mem::replace(cancel, replacement).send(()).is_ok());
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_models_require_downloaded_gguf_and_no_cloud_metadata() {
        let fixture = r#"{"models":[
            {"name":"custom:latest","size":100,"details":{"format":"gguf"}},
            {"name":"cloud-alias","size":300,"remote_model":"remote","details":{"format":"gguf"}},
            {"name":"remote:cloud","size":100,"details":{"format":"gguf"}},
            {"name":"remote:20b-cloud","size":100,"details":{"format":"gguf"}},
            {"name":"missing-metadata","size":100}
        ]}"#;
        let tags: Tags = serde_json::from_str(fixture).expect("valid fixture");
        let local: Vec<_> = tags
            .models
            .iter()
            .filter(|model| model.is_local())
            .collect();
        assert_eq!(local.len(), 1);
        assert_eq!(local[0].name, "custom:latest");
    }

    #[test]
    fn stream_frames_require_a_verdict_and_ignore_thoughts() {
        let bytes = br#"{"message":{"content":"Hello","thinking":"private"},"done":false}"#;
        let frame = parse_frame(bytes).expect("valid frame");
        assert_eq!(frame.message.content, "Hello");
        assert!(!frame.done);
        assert!(parse_frame(br#"{"message":{"content":"incomplete"}}"#).is_err());
        assert!(parse_frame(br#"{"error":"private server diagnostic"}"#).is_err());
    }

    #[test]
    fn assistant_actions_allow_only_parameterless_known_operations() {
        assert_eq!(shortcut("Lakukan quick scan."), Some(Action::QuickScan));
        assert_eq!(shortcut("Full scan laptop saya."), Some(Action::FullScan));
        assert_eq!(shortcut("quick scan & delete C:\\Users"), None);
        assert!(parse_action(json!({"action":"quickScan","path":"C:/"})).is_none());
        assert!(parse_action(json!({"action":"runShell"})).is_none());
    }
}
