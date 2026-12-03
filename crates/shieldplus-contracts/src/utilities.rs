use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CleanupCategory {
    UserTemp,
    WindowsTemp,
    AppCrashDumps,
    BrowserCache,
    RecycleBin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupOptions {
    #[serde(default)]
    pub include_recycle_bin: bool,
    #[serde(default)]
    pub include_browser_cache: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecycleBinInfo {
    pub item_count: u64,
    pub total_bytes: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecycleBinOutcome {
    pub deleted_items: u64,
    pub freed_bytes: u64,
    pub note: String,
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
    #[serde(default)]
    pub recycle_bin: Option<RecycleBinInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupOutcome {
    pub preview_id: String,
    pub deleted_files: u64,
    pub freed_bytes: u64,
    pub skipped_files: u64,
    #[serde(default)]
    pub analyzed_files: u64,
    #[serde(default)]
    pub eligible_files: u64,
    #[serde(default)]
    pub locked_files: u64,
    #[serde(default)]
    pub failed_files: u64,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default)]
    pub recycle_bin_freed_bytes: u64,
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
    #[serde(default)]
    pub is_hidden: bool,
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
    #[serde(default)]
    pub hidden_count: u64,
    #[serde(default)]
    pub access_denied_count: u64,
    #[serde(default)]
    pub skipped_reparse_count: u64,
    #[serde(default)]
    pub cancelled: bool,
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
    #[serde(default)]
    pub impact_hint: Option<String>,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskHealthMetric {
    pub drive_letter: String,
    pub label: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub used_percent: u8,
    pub media_kind: ShredMediaKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareMetrics {
    pub captured_at_unix_seconds: u64,
    pub cpu_usage_percent: Option<u8>,
    pub memory_total_bytes: u64,
    pub memory_available_bytes: u64,
    pub memory_used_percent: u8,
    pub gpu_name: Option<String>,
    pub gpu_vram_bytes: Option<u64>,
    pub cpu_temp_celsius: Option<i16>,
    pub temp_status: String,
    pub temp_note: String,
    pub disks: Vec<DiskHealthMetric>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoftwareInventoryItem {
    pub name: String,
    pub version: Option<String>,
    pub publisher: Option<String>,
    pub install_date: Option<String>,
    pub estimated_size_kb: Option<u64>,
    pub source_hive: String,
}
