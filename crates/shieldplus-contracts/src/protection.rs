use serde::{Deserialize, Serialize};

use crate::scan::ScanMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ServiceConnectionState {
    ScmRunning,
    LocalSession,
    Stopped,
    Paused,
    Pending,
    #[default]
    NotInstalled,
    Disconnected,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ResourceProfile {
    #[default]
    Balanced,
    Performance,
    Battery,
    Gaming,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UsbPolicy {
    #[default]
    Ask,
    AutoScan,
    Manual,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitoringStatus {
    pub enabled: bool,
    pub active: bool,
    pub watched_paths: Vec<String>,
    pub queued_events: u64,
    pub processed_events: u64,
    pub overflow_reconciliations: u64,
    pub coverage_gap: bool,
    pub last_event_unix_seconds: Option<u64>,
    pub enforcement_note: String,
    pub policy_revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemovableDevice {
    pub volume_id: String,
    pub device_id: String,
    pub label: String,
    pub mount_point: String,
    pub bus_type: String,
    pub scan_status: String,
    pub last_scanned_unix_seconds: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScheduleCadence {
    Daily,
    Weekly,
    IntervalHours,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MissedRunPolicy {
    RunOnceOnResume,
    SkipUntilNext,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSchedule {
    pub id: String,
    pub name: String,
    pub mode: ScanMode,
    pub targets: Vec<String>,
    pub cadence: ScheduleCadence,
    pub hour_utc: u8,
    pub minute_utc: u8,
    pub weekday: Option<u8>,
    pub interval_hours: Option<u32>,
    pub timezone: String,
    pub missed_run_policy: MissedRunPolicy,
    pub next_run_unix_seconds: u64,
    pub last_run_unix_seconds: Option<u64>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BehavioralCategory {
    RansomwareBurst,
    CryptominingHeuristic,
    PersistenceChange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AlertSeverity {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BehavioralAlertStatus {
    Open,
    Dismissed,
    Quarantined,
    Restored,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BehavioralAlert {
    pub id: String,
    pub category: BehavioralCategory,
    pub severity: AlertSeverity,
    pub confidence_percent: u8,
    pub process_name: String,
    pub process_id: Option<u32>,
    pub target_path: Option<String>,
    pub evidence: String,
    pub heuristic_note: String,
    pub created_at_unix_seconds: u64,
    pub status: BehavioralAlertStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OnAccessStatus {
    Blocked,
    Enforced,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OnAccessCapability {
    pub status: OnAccessStatus,
    pub driver_signed: bool,
    pub hvci_compatible: bool,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtectionOverview {
    pub monitoring: MonitoringStatus,
    pub usb_policy: UsbPolicy,
    pub devices: Vec<RemovableDevice>,
    pub schedules: Vec<ScanSchedule>,
    pub resource_profile: ResourceProfile,
    pub on_battery: Option<bool>,
    pub fullscreen_detected: bool,
    pub behavioral_monitoring_enabled: bool,
    pub behavioral_alerts: Vec<BehavioralAlert>,
    pub on_access: OnAccessCapability,
}
