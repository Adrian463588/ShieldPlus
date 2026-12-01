use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CleanupCategory {
    UserTemp,
    WindowsTemp,
    AppCrashDumps,
    BrowserCache,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupCandidate {
    pub id: String,
    pub category: CleanupCategory,
    pub path: String,
    pub size_bytes: u64,
    pub file_count: u64,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupPreview {
    pub preview_id: String,
    pub created_at_unix_seconds: u64,
    pub total_bytes: u64,
    pub skipped_count: u64,
    pub candidates: Vec<CleanupCandidate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupOutcome {
    pub preview_id: String,
    pub deleted_files: u64,
    pub freed_bytes: u64,
    pub skipped_files: u64,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageEntry {
    pub path: String,
    pub name: String,
    pub size_bytes: u64,
    pub is_dir: bool,
    pub item_count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageAnalysis {
    pub root_path: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub measured_bytes: u64,
    pub top_entries: Vec<StorageEntry>,
    pub bounded_note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupItem {
    pub id: String,
    pub name: String,
    pub command: String,
    pub publisher: Option<String>,
    pub location: String,
    pub enabled: bool,
    pub reversible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShredMediaKind {
    Hdd,
    Ssd,
    Removable,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShredPreviewItem {
    pub path: String,
    pub size_bytes: u64,
    pub media_kind: ShredMediaKind,
    pub allowed: bool,
    pub warning: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShredPreview {
    pub preview_id: String,
    pub created_at_unix_seconds: u64,
    pub items: Vec<ShredPreviewItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShredOutcome {
    pub preview_id: String,
    pub shredded_files: u64,
    pub failed_files: u64,
    pub messages: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowsUpdateItem {
    pub id: String,
    pub title: String,
    pub kb: Option<String>,
    pub size_bytes: Option<u64>,
    pub downloaded: bool,
    pub reboot_required: bool,
    pub severity: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowsUpdateReport {
    pub source: String,
    pub reboot_pending: bool,
    pub updates: Vec<WindowsUpdateItem>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverInventoryItem {
    pub device_name: String,
    pub manufacturer: String,
    pub provider: String,
    pub driver_version: String,
    pub driver_date: Option<String>,
    pub inf_name: Option<String>,
    pub signed: Option<bool>,
}
