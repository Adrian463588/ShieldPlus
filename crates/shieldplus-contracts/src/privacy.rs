use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaDeviceKind {
    Camera,
    Microphone,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaPrivacyEntry {
    pub device_kind: MediaDeviceKind,
    pub app_id: String,
    pub app_name: String,
    pub allowed: Option<bool>,
    pub last_used_unix_seconds: Option<u64>,
    pub currently_in_use: bool,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrivacyAuditReport {
    pub camera_apps: u64,
    pub microphone_apps: u64,
    pub active_camera_count: u64,
    pub active_microphone_count: u64,
    pub entries: Vec<MediaPrivacyEntry>,
    pub telemetry_coverage: String,
    pub limitations: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParentalFilterPolicy {
    pub enabled: bool,
    pub blocked_categories: Vec<String>,
    pub custom_blocked_domains: Vec<String>,
    pub allowed_exceptions: Vec<String>,
    pub revision: u64,
    pub scope_note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VulnerabilitySeverity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VulnerabilityFinding {
    pub id: String,
    pub software_name: String,
    pub installed_version: String,
    pub fixed_version: Option<String>,
    pub advisory_id: String,
    pub severity: VulnerabilitySeverity,
    pub confidence: String,
    pub evidence: String,
    pub remediation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VulnerabilityReport {
    pub os_version: String,
    pub os_build: String,
    pub feed_version: Option<String>,
    pub feed_built_at_unix_seconds: Option<u64>,
    pub feed_stale: bool,
    pub scanned_apps: u64,
    pub unknown_version_apps: u64,
    pub findings: Vec<VulnerabilityFinding>,
    pub limitations: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MitigationState {
    Enabled,
    Disabled,
    Unknown,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MitigationCheck {
    pub name: String,
    pub state: MitigationState,
    pub source: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrivacyOverview {
    pub media_audit: PrivacyAuditReport,
    pub parental_policy: ParentalFilterPolicy,
    pub vulnerability_report: VulnerabilityReport,
    pub mitigations: Vec<MitigationCheck>,
    pub antispam_note: String,
    pub memory_rootkit_gate_note: String,
}
