use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RepoAdoptionDecision {
    Reuse,
    Repair,
    New,
    Defer,
    Reject,
    ReferenceOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoAuditEntry {
    pub repo: String,
    pub commit_sha: String,
    pub license_spdx: String,
    pub decision: RepoAdoptionDecision,
    pub feature_ids: String,
    pub notes: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SignatureTrustStatus {
    Verified,
    Unsigned,
    Untrusted,
    Revoked,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IntegrityBaselineStatus {
    Healthy,
    ModifiedHash,
    SignatureChanged,
    Missing,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrityBaselineEntry {
    pub id: String,
    pub path: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub signature_status: SignatureTrustStatus,
    pub publisher: Option<String>,
    pub status: IntegrityBaselineStatus,
    pub approved_at_unix_seconds: u64,
    pub last_checked_unix_seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CanaryStatus {
    #[default]
    Inactive,
    ArmedAlertOnly,
    TriggeredAlert,
    BlockedOrMissing,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanaryState {
    pub enabled: bool,
    pub directory: Option<String>,
    pub canary_files: Vec<String>,
    pub status: CanaryStatus,
    pub last_event_unix_seconds: Option<u64>,
    pub last_event_detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StaticPeInspection {
    pub path: String,
    pub is_pe: bool,
    pub machine: Option<String>,
    pub is_64_bit: bool,
    pub subsystem: Option<String>,
    pub section_count: u16,
    pub section_names: Vec<String>,
    pub compile_timestamp_unix: Option<u32>,
    pub has_authenticode_dir: bool,
    pub signature_status: SignatureTrustStatus,
    pub publisher: Option<String>,
    pub sha256: String,
    pub warnings: Vec<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorrelatedThreatRecord {
    pub id: String,
    pub dedup_key: String,
    pub subject_path: String,
    pub sha256: Option<String>,
    pub engines: Vec<String>,
    pub severity: String,
    pub hit_count: u32,
    pub first_seen_unix_seconds: u64,
    pub last_seen_unix_seconds: u64,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeferredCapabilityNote {
    pub capability: String,
    pub decision: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedSecurityOverview {
    pub baselines: Vec<IntegrityBaselineEntry>,
    pub canary: CanaryState,
    pub correlated_threats: Vec<CorrelatedThreatRecord>,
    pub deferred: Vec<DeferredCapabilityNote>,
    #[serde(default)]
    pub repo_audits: Vec<RepoAuditEntry>,
}
