use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FirewallProfile {
    Domain,
    Private,
    Public,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FirewallDirection {
    Inbound,
    Outbound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FirewallAction {
    Allow,
    Block,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirewallProfileStatus {
    pub profile: FirewallProfile,
    pub enabled: Option<bool>,
    pub inbound_default: String,
    pub outbound_default: String,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirewallRuleEntry {
    pub id: String,
    pub name: String,
    pub application_path: String,
    pub direction: FirewallDirection,
    pub action: FirewallAction,
    pub profile: FirewallProfile,
    pub protocol: String,
    pub port: Option<String>,
    pub enabled: bool,
    pub revision: u64,
    pub owned_by_shieldplus: bool,
    pub applied_in_windows: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirewallRuleDraft {
    pub id: Option<String>,
    pub name: String,
    pub application_path: String,
    pub direction: FirewallDirection,
    pub action: FirewallAction,
    pub profile: FirewallProfile,
    pub protocol: String,
    pub port: Option<String>,
    pub enabled: bool,
    pub expected_revision: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkConnectionEntry {
    pub protocol: String,
    pub local_addr: String,
    pub local_port: u16,
    pub remote_addr: Option<String>,
    pub remote_port: Option<u16>,
    pub state: String,
    pub pid: u32,
    pub process_name: String,
    pub process_path: Option<String>,
    pub identity_verified: bool,
    pub observed_at_unix_seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DnsAction {
    Block,
    Allow,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsRuleEntry {
    pub id: String,
    pub domain: String,
    pub action: DnsAction,
    pub category: String,
    pub source: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsProtectionStatus {
    pub enabled: bool,
    pub hosts_sinkhole_active: bool,
    pub feed_version: Option<String>,
    pub feed_updated_at_unix_seconds: Option<u64>,
    pub blocked_domains_count: u64,
    pub custom_rules: Vec<DnsRuleEntry>,
    pub doh_limitation_note: String,
    pub resolver_status: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserExtensionStatus {
    pub bundle_available: bool,
    pub bundle_path: Option<String>,
    pub connected_browsers: Vec<String>,
    pub https_mitm_disabled: bool,
    pub status_label: String,
    pub limitation_note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkOverview {
    pub profiles: Vec<FirewallProfileStatus>,
    pub rules: Vec<FirewallRuleEntry>,
    pub connections: Vec<NetworkConnectionEntry>,
    pub dns: DnsProtectionStatus,
    pub browser_extension: BrowserExtensionStatus,
}
