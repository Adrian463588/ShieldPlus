use serde::{Deserialize, Serialize};

use crate::utilities::CleanupOptions;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OllamaInstallState {
    Healthy,
    InstalledNotRunning,
    #[default]
    Missing,
    IncompatibleVersion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OllamaCloudState {
    #[default]
    DisabledByUser,
    EnabledUnverified,
    AvailableChatOnly,
    AuthRequired,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OllamaModelCompatibility {
    Compatible,
    NoToolCallingWarning,
    HeavyForHardwareWarning,
    CloudOnly,
    #[default]
    Incompatible,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OllamaModelInfo {
    pub name: String,
    pub size_bytes: u64,
    pub parameter_size: Option<String>,
    pub quantization_level: Option<String>,
    pub family: Option<String>,
    pub is_cloud: bool,
    pub remote_host: Option<String>,
    pub capabilities: Vec<String>,
    pub compatibility: OllamaModelCompatibility,
    pub compatibility_note: String,
    pub recommended_for_rtx2060: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OllamaDiscoveryStatus {
    pub endpoint: String,
    pub install_state: OllamaInstallState,
    pub version: Option<String>,
    pub binary_path: Option<String>,
    pub models_dir_override: Option<String>,
    pub recommended_default_model: String,
    pub active_model: Option<String>,
    pub loaded_models: Vec<String>,
    pub local_models: Vec<OllamaModelInfo>,
    pub cloud_models: Vec<OllamaModelInfo>,
    pub cloud_enabled: bool,
    pub cloud_state: OllamaCloudState,
    pub cloud_guidance: Option<String>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OllamaPullRequest {
    pub model: String,
    pub consented: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OllamaPullProgress {
    pub model: String,
    pub status: String,
    pub completed_bytes: u64,
    pub total_bytes: u64,
    pub done: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssistantLanguage {
    #[default]
    En,
    Id,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssistantActionKind {
    StartQuickScan,
    StartFullScan,
    StartCustomScan,
    CancelActiveScan,
    RunFreshclamUpdate,
    CheckWindowsUpdates,
    PreviewCleanup,
    ExecuteCleanup,
    EmptyRecycleBin,
    SetStartupItemEnabled,
    ApproveIntegrityBaseline,
    CheckIntegrityBaselines,
    GetProtectionOverview,
    GetNetworkOverview,
    GetUpdateStatus,
    GetLastScan,
    GetStorageAnalysis,
    GetHardwareMetrics,
    GetStartupItems,
    GetInstalledSoftware,
    GetAdvancedSecurityOverview,
    ExplainCapabilities,
}

impl AssistantActionKind {
    /// Returns whether invoking this action mutates host state or triggers a heavy OS/engine job.
    #[must_use]
    pub const fn requires_user_confirmation(self) -> bool {
        matches!(
            self,
            Self::StartQuickScan
                | Self::StartFullScan
                | Self::StartCustomScan
                | Self::CancelActiveScan
                | Self::RunFreshclamUpdate
                | Self::CheckWindowsUpdates
                | Self::ExecuteCleanup
                | Self::EmptyRecycleBin
                | Self::SetStartupItemEnabled
                | Self::ApproveIntegrityBaseline
                | Self::CheckIntegrityBaselines
        )
    }

    /// Returns whether Cloud-mode chat must refuse triggering this local operation (`E11-F07`).
    #[must_use]
    pub const fn blocked_in_cloud_mode(self) -> bool {
        self.requires_user_confirmation()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssistantIntentProposal {
    pub kind: AssistantActionKind,
    pub requires_confirmation: bool,
    pub blocked_in_cloud_mode: bool,
    #[serde(default)]
    pub target_paths: Vec<String>,
    #[serde(default)]
    pub startup_item_id: Option<String>,
    #[serde(default)]
    pub startup_enabled: Option<bool>,
    #[serde(default)]
    pub cleanup_options: CleanupOptions,
    #[serde(default)]
    pub cleanup_preview_id: Option<String>,
    #[serde(default)]
    pub cleanup_candidate_ids: Vec<String>,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssistantTurn {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssistantChatRequest {
    pub message: String,
    #[serde(default)]
    pub language: Option<AssistantLanguage>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub allow_cloud: bool,
    #[serde(default)]
    pub max_context_tokens: Option<u32>,
    #[serde(default)]
    pub recent_turns: Vec<AssistantTurn>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantStreamEvent {
    pub session_id: String,
    pub token_delta: Option<String>,
    pub done: bool,
    pub proposed_action: Option<AssistantIntentProposal>,
    pub fallback_notice: Option<String>,
    pub policy_blocked_reason: Option<String>,
    pub latency_ms: Option<u64>,
    pub used_model: Option<String>,
    pub used_cloud: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssistantActionExecuteRequest {
    pub action: AssistantIntentProposal,
    pub user_confirmed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantActionResult {
    pub executed: bool,
    pub kind: AssistantActionKind,
    pub summary: String,
    pub data: serde_json::Value,
    pub error: Option<String>,
}
