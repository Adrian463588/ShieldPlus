use std::{
    collections::HashMap,
    ffi::c_void,
    net::{Ipv4Addr, Ipv6Addr},
    os::windows::ffi::OsStrExt,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use shieldplus_contracts::network::{
    FirewallAction, FirewallDirection, FirewallProfile, FirewallProfileStatus, FirewallRuleEntry,
    NetworkConnectionEntry,
};
use windows::{
    Win32::{
        Foundation::{
            CloseHandle, ERROR_CANCELLED, ERROR_INSUFFICIENT_BUFFER, GetLastError, HANDLE,
            RPC_E_CHANGED_MODE,
        },
        NetworkManagement::{
            IpHelper::{
                GetExtendedTcpTable, GetExtendedUdpTable, MIB_TCP6TABLE_OWNER_PID,
                MIB_TCPTABLE_OWNER_PID, MIB_UDP6TABLE_OWNER_PID, MIB_UDPTABLE_OWNER_PID,
                TCP_TABLE_OWNER_PID_ALL, UDP_TABLE_OWNER_PID,
            },
            WindowsFirewall::{
                INetFwPolicy2, INetFwRule, NET_FW_ACTION_ALLOW, NET_FW_ACTION_BLOCK,
                NET_FW_IP_PROTOCOL_ANY, NET_FW_IP_PROTOCOL_TCP, NET_FW_IP_PROTOCOL_UDP,
                NET_FW_PROFILE2_ALL, NET_FW_PROFILE2_DOMAIN, NET_FW_PROFILE2_PRIVATE,
                NET_FW_PROFILE2_PUBLIC, NET_FW_RULE_DIR_IN, NET_FW_RULE_DIR_OUT, NetFwPolicy2,
                NetFwRule,
            },
        },
        Networking::WinSock::{AF_INET, AF_INET6},
        System::{
            Com::{
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
                CoUninitialize,
            },
            Threading::{
                GetExitCodeProcess, OpenProcess, PROCESS_NAME_WIN32,
                PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW, WaitForSingleObject,
            },
            Variant::VARIANT,
        },
        UI::Shell::{
            SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
        },
    },
    core::{BSTR, Interface, PCWSTR, PWSTR},
};

pub const OWNED_RULE_GROUP: &str = "ShieldPlus";
pub const OWNED_RULE_PREFIX: &str = "ShieldPlus - ";

struct ComGuard(bool);

impl ComGuard {
    fn init() -> Result<Self, String> {
        // SAFETY: Initializes COM apartment on current thread if not already initialized.
        #[allow(unsafe_code)]
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if hr.is_ok() {
            Ok(Self(true))
        } else if hr == RPC_E_CHANGED_MODE {
            Ok(Self(false))
        } else {
            Err(format!("COM initialization failed: {hr}"))
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: Balances a successful `CoInitializeEx` on this thread.
            #[allow(unsafe_code)]
            unsafe {
                CoUninitialize();
            }
        }
    }
}

/// Queries live Windows Firewall profile states (`Domain`, `Private`, `Public`) read-only via `INetFwPolicy2`.
#[must_use]
pub fn query_firewall_profiles() -> Vec<FirewallProfileStatus> {
    let Ok(_com) = ComGuard::init() else {
        return unknown_profiles("COM unavailable");
    };
    // SAFETY: Creates `NetFwPolicy2` COM instance.
    #[allow(unsafe_code)]
    let policy: Result<INetFwPolicy2, _> =
        unsafe { CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER) };
    let Ok(policy) = policy else {
        return unknown_profiles("Windows Firewall policy API unavailable");
    };

    [
        (FirewallProfile::Domain, NET_FW_PROFILE2_DOMAIN),
        (FirewallProfile::Private, NET_FW_PROFILE2_PRIVATE),
        (FirewallProfile::Public, NET_FW_PROFILE2_PUBLIC),
    ]
    .into_iter()
    .map(|(profile, flag)| {
        // SAFETY: `policy` is a valid `INetFwPolicy2` COM interface.
        #[allow(unsafe_code)]
        let enabled = unsafe { policy.get_FirewallEnabled(flag) }
            .ok()
            .map(windows::Win32::Foundation::VARIANT_BOOL::as_bool);
        // SAFETY: `policy` is a valid `INetFwPolicy2` COM interface.
        #[allow(unsafe_code)]
        let inbound = unsafe { policy.get_DefaultInboundAction(flag) }.map_or_else(
            |_| "Unknown".to_owned(),
            |act| {
                if act == NET_FW_ACTION_BLOCK {
                    "Block".to_owned()
                } else {
                    "Allow".to_owned()
                }
            },
        );
        // SAFETY: `policy` is a valid `INetFwPolicy2` COM interface.
        #[allow(unsafe_code)]
        let outbound = unsafe { policy.get_DefaultOutboundAction(flag) }.map_or_else(
            |_| "Unknown".to_owned(),
            |act| {
                if act == NET_FW_ACTION_BLOCK {
                    "Block".to_owned()
                } else {
                    "Allow".to_owned()
                }
            },
        );

        FirewallProfileStatus {
            profile,
            enabled,
            inbound_default: inbound,
            outbound_default: outbound,
            source: "Windows Firewall (INetFwPolicy2)".to_owned(),
        }
    })
    .collect()
}

fn unknown_profiles(reason: &str) -> Vec<FirewallProfileStatus> {
    [
        FirewallProfile::Domain,
        FirewallProfile::Private,
        FirewallProfile::Public,
    ]
    .into_iter()
    .map(|profile| FirewallProfileStatus {
        profile,
        enabled: None,
        inbound_default: "Unknown".to_owned(),
        outbound_default: "Unknown".to_owned(),
        source: reason.to_owned(),
    })
    .collect()
}

/// Normalizes a Windows Firewall application path.
/// Returns `None` for empty strings, `"*"`, or `"any"` so COM `SetApplicationName` is omitted
/// (passing `"*"` directly to `INetFwRule::SetApplicationName` fails with `E_INVALIDARG`).
#[must_use]
pub fn normalize_firewall_application_path(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_matches('"').trim();
    if trimmed.is_empty() || trimmed == "*" || trimmed.eq_ignore_ascii_case("any") {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

/// Validates that an optional Windows Firewall application path is either omitted (`*`)
/// or points to an existing absolute executable path on disk.
///
/// # Errors
/// Returns a descriptive error string when an explicit path is malformed or missing.
pub fn validate_firewall_application_path(raw: &str) -> Result<Option<String>, String> {
    let Some(norm) = normalize_firewall_application_path(raw) else {
        return Ok(None);
    };
    if norm.chars().any(char::is_control) {
        return Err("Firewall program path contains invalid control characters.".to_owned());
    }
    let path = Path::new(&norm);
    if !path.is_absolute() || !path.is_file() {
        return Err(format!(
            "Firewall program path '{norm}' must be '*' or an existing absolute executable path."
        ));
    }
    Ok(Some(norm))
}

/// Returns whether a Windows Firewall / COM error message indicates missing OS privilege (`E_ACCESSDENIED`).
#[must_use]
pub fn is_windows_access_denied_error(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("0x80070005")
        || lower.contains("e_accessdenied")
        || lower.contains("access is denied")
        || lower.contains("requires elevation")
        || lower.contains("administrator privileges")
        || lower.contains("uac elevation was cancelled")
}

/// Safely enables a turned-off Windows Firewall profile via `INetFwPolicy2` without ever disabling firewall protection.
///
/// # Errors
/// Returns an error if COM fails or caller lacks Administrator elevation.
pub fn enable_firewall_profile(profile: FirewallProfile) -> Result<(), String> {
    let _com = ComGuard::init()?;
    // SAFETY: Instantiates `NetFwPolicy2` COM interface.
    #[allow(unsafe_code)]
    let policy: INetFwPolicy2 =
        unsafe { CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER) }
            .map_err(|e| format!("Windows Firewall API unavailable: {e}"))?;
    let targets = match profile {
        FirewallProfile::Domain => [NET_FW_PROFILE2_DOMAIN].as_slice(),
        FirewallProfile::Private => [NET_FW_PROFILE2_PRIVATE].as_slice(),
        FirewallProfile::Public => [NET_FW_PROFILE2_PUBLIC].as_slice(),
        FirewallProfile::All => [
            NET_FW_PROFILE2_DOMAIN,
            NET_FW_PROFILE2_PRIVATE,
            NET_FW_PROFILE2_PUBLIC,
        ]
        .as_slice(),
    };
    for &flag in targets {
        // SAFETY: `policy` is a valid `INetFwPolicy2` COM object and `flag` is a standard Windows Firewall profile.
        #[allow(unsafe_code)]
        unsafe {
            policy
                .put_FirewallEnabled(flag, windows::Win32::Foundation::VARIANT_BOOL::from(true))
                .map_err(|e| {
                    format!("Enabling Windows Firewall profile requires elevation: {e}")
                })?;
        }
    }
    Ok(())
}

/// Validates and normalizes a Windows Firewall port specification (`"443"`, `"80,443"`, `"8000-8080"`).
///
/// # Errors
/// Returns an error if the port specification contains non-port characters or out-of-range numbers.
pub fn sanitize_firewall_port_spec(raw: &str) -> Result<Option<String>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "*" {
        return Ok(None);
    }
    let mut parts = Vec::new();
    for token in trimmed.split(',') {
        let item = token.trim();
        if item.is_empty() {
            return Err("Empty port token in port list.".to_owned());
        }
        if let Some((start_s, end_s)) = item.split_once('-') {
            let start: u16 = start_s
                .trim()
                .parse()
                .map_err(|_| format!("Invalid port range start '{start_s}'."))?;
            let end: u16 = end_s
                .trim()
                .parse()
                .map_err(|_| format!("Invalid port range end '{end_s}'."))?;
            if start == 0 || end == 0 || start > end {
                return Err(format!("Port range '{item}' must be within 1-65535."));
            }
            parts.push(format!("{start}-{end}"));
        } else {
            let port: u16 = item
                .parse()
                .map_err(|_| format!("Invalid port number '{item}'."))?;
            if port == 0 {
                return Err("Port 0 is not valid for a firewall rule.".to_owned());
            }
            parts.push(port.to_string());
        }
    }
    Ok(Some(parts.join(",")))
}

/// Quotes one Windows command-line argument according to `CommandLineToArgvW` rules.
#[must_use]
pub fn format_windows_command_arg(arg: &str) -> String {
    if !arg.is_empty()
        && !arg
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '"' | '\t' | '\n' | '\r'))
    {
        return arg.to_owned();
    }
    let mut out = String::with_capacity(arg.len() + 2);
    out.push('"');
    let mut backslashes = 0_usize;
    for ch in arg.chars() {
        if ch == '\\' {
            backslashes += 1;
        } else if ch == '"' {
            for _ in 0..=(backslashes * 2) {
                out.push('\\');
            }
            out.push('"');
            backslashes = 0;
        } else {
            for _ in 0..backslashes {
                out.push('\\');
            }
            backslashes = 0;
            out.push(ch);
        }
    }
    for _ in 0..(backslashes * 2) {
        out.push('\\');
    }
    out.push('"');
    out
}

/// Outcome of a Windows native UAC (`ShellExecuteExW` `"runas"`) elevated helper execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElevationOutcome {
    Succeeded,
    Cancelled,
}

/// Runs a known `ShieldPlus` executable directly with Windows UAC elevation (`"runas"`), without any shell.
///
/// # Errors
/// Returns an error if executable launch fails, times out, or exits with a non-zero exit code.
pub fn run_elevated_executable(
    exe_path: &Path,
    args: &[String],
) -> Result<ElevationOutcome, String> {
    let verb_w: Vec<u16> = "runas\0".encode_utf16().collect();
    let file_w: Vec<u16> = exe_path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let joined_params = args
        .iter()
        .map(|a| format_windows_command_arg(a))
        .collect::<Vec<_>>()
        .join(" ");
    let params_w: Vec<u16> = joined_params
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    let mut info = SHELLEXECUTEINFOW {
        cbSize: u32::try_from(std::mem::size_of::<SHELLEXECUTEINFOW>()).unwrap_or(0),
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: PCWSTR(verb_w.as_ptr()),
        lpFile: PCWSTR(file_w.as_ptr()),
        lpParameters: if joined_params.is_empty() {
            PCWSTR::null()
        } else {
            PCWSTR(params_w.as_ptr())
        },
        nShow: 0, // SW_HIDE
        ..Default::default()
    };

    // SAFETY: `info` points to null-terminated UTF-16 buffers valid for the duration of `ShellExecuteExW`.
    #[allow(unsafe_code)]
    let exec_res = unsafe { ShellExecuteExW(&raw mut info) };
    if let Err(err) = exec_res {
        // SAFETY: Reads thread-local Win32 error immediately after `ShellExecuteExW`.
        #[allow(unsafe_code)]
        let last = unsafe { GetLastError() };
        if last == ERROR_CANCELLED || err.code() == ERROR_CANCELLED.to_hresult() {
            return Ok(ElevationOutcome::Cancelled);
        }
        return Err(format!("Windows UAC elevation failed: {err}"));
    }

    let handle = info.hProcess;
    if handle.is_invalid() {
        return Ok(ElevationOutcome::Succeeded);
    }
    let _guard = OwnedProcessHandle(handle);
    // SAFETY: `handle` is a valid process handle owned by `_guard`.
    #[allow(unsafe_code)]
    let wait = unsafe { WaitForSingleObject(handle, 30_000) };
    if wait.0 != 0 {
        return Err("Elevated firewall helper timed out before completing.".to_owned());
    }
    let mut exit_code = 1_u32;
    // SAFETY: Queries exit code from completed process handle.
    #[allow(unsafe_code)]
    unsafe {
        GetExitCodeProcess(handle, &raw mut exit_code)
            .map_err(|e| format!("Failed reading elevated helper exit code: {e}"))?;
    }
    if exit_code == 0 {
        Ok(ElevationOutcome::Succeeded)
    } else {
        Err(format!(
            "Elevated firewall operation failed with exit code {exit_code}."
        ))
    }
}

/// Lists `ShieldPlus`-owned rules (`Grouping == "ShieldPlus"` and `"ShieldPlus - "` prefix),
/// surfacing COM availability errors cleanly for reconciliation callers.
///
/// # Errors
/// Returns an error if Windows Firewall COM APIs cannot be queried.
pub fn list_owned_firewall_rules_checked() -> Result<Vec<FirewallRuleEntry>, String> {
    let _com = ComGuard::init()?;
    // SAFETY: Creates `NetFwPolicy2` COM instance.
    #[allow(unsafe_code)]
    let policy: INetFwPolicy2 =
        unsafe { CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER) }
            .map_err(|e| format!("Windows Firewall API unavailable: {e}"))?;
    // SAFETY: Reads `Rules` collection from valid `INetFwPolicy2`.
    #[allow(unsafe_code)]
    let rules = unsafe { policy.Rules() }.map_err(|e| format!("Failed reading rules: {e}"))?;
    // SAFETY: Obtains `IEnumVARIANT` from `INetFwRules::_NewEnum`.
    #[allow(unsafe_code)]
    let enum_unk =
        unsafe { rules._NewEnum() }.map_err(|e| format!("Failed enumerating rules: {e}"))?;
    let enum_var: windows::Win32::System::Ole::IEnumVARIANT = enum_unk
        .cast()
        .map_err(|e| format!("Failed casting rule enumerator: {e}"))?;

    let mut owned = Vec::new();
    loop {
        let mut item = [VARIANT::default()];
        let mut fetched = 0_u32;
        // SAFETY: `enum_var` is a valid COM enumerator; fetches one VARIANT at a time.
        #[allow(unsafe_code)]
        let hr = unsafe { enum_var.Next(&mut item, &raw mut fetched) };
        if hr.is_err() || fetched == 0 {
            break;
        }
        let Ok(dispatch) = windows::Win32::System::Com::IDispatch::try_from(&item[0]) else {
            continue;
        };
        let Ok(rule): Result<INetFwRule, _> = dispatch.cast() else {
            continue;
        };
        if let Some(entry) = extract_owned_rule(&rule) {
            owned.push(entry);
        }
    }
    Ok(owned)
}

/// Lists `ShieldPlus`-owned rules (`Grouping == "ShieldPlus"` and `"ShieldPlus - "` prefix).
#[must_use]
pub fn list_owned_firewall_rules() -> Vec<FirewallRuleEntry> {
    list_owned_firewall_rules_checked().unwrap_or_default()
}

/// Applies or updates a ShieldPlus-owned firewall rule in Windows Firewall.
/// Never touches foreign rules or Group Policy rules.
///
/// # Errors
/// Returns an error when COM fails or the caller lacks Windows administrator privileges.
pub fn apply_owned_firewall_rule(entry: &FirewallRuleEntry) -> Result<(), String> {
    let validated_app = validate_firewall_application_path(&entry.application_path)?;
    let _com = ComGuard::init()?;
    // SAFETY: Instantiates `NetFwPolicy2` and `NetFwRule`.
    #[allow(unsafe_code)]
    let policy: INetFwPolicy2 =
        unsafe { CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER) }
            .map_err(|e| format!("Windows Firewall API unavailable: {e}"))?;
    // SAFETY: Reads rules collection.
    #[allow(unsafe_code)]
    let rules = unsafe { policy.Rules() }.map_err(|e| format!("Failed reading rules: {e}"))?;

    let scoped_name = scoped_rule_name(&entry.name);
    // Remove any existing owned rule with the same scoped name cleanly before adding.
    // SAFETY: Removing a nonexistent rule is ignored safely; only removes `ShieldPlus - ` prefixed name.
    #[allow(unsafe_code)]
    unsafe {
        let _ = rules.Remove(&BSTR::from(scoped_name.as_str()));
    }

    // SAFETY: Creates a new `NetFwRule` instance.
    #[allow(unsafe_code)]
    let rule: INetFwRule = unsafe { CoCreateInstance(&NetFwRule, None, CLSCTX_INPROC_SERVER) }
        .map_err(|e| format!("Failed creating firewall rule object: {e}"))?;

    // SAFETY: All setters operate on the newly created `INetFwRule` COM object.
    #[allow(unsafe_code)]
    unsafe {
        rule.SetName(&BSTR::from(scoped_name.as_str()))
            .map_err(|e| e.to_string())?;
        rule.SetGrouping(&BSTR::from(OWNED_RULE_GROUP))
            .map_err(|e| e.to_string())?;
        rule.SetDescription(&BSTR::from("Managed by ShieldPlus firewall policy"))
            .map_err(|e| e.to_string())?;
        if let Some(app_path) = validated_app {
            rule.SetApplicationName(&BSTR::from(app_path.as_str()))
                .map_err(|e| format!("Invalid program path '{app_path}': {e}"))?;
        }
        rule.SetDirection(match entry.direction {
            FirewallDirection::Inbound => NET_FW_RULE_DIR_IN,
            FirewallDirection::Outbound => NET_FW_RULE_DIR_OUT,
        })
        .map_err(|e| e.to_string())?;
        rule.SetAction(match entry.action {
            FirewallAction::Allow => NET_FW_ACTION_ALLOW,
            FirewallAction::Block => NET_FW_ACTION_BLOCK,
        })
        .map_err(|e| e.to_string())?;
        rule.SetProfiles(match entry.profile {
            FirewallProfile::Domain => NET_FW_PROFILE2_DOMAIN.0,
            FirewallProfile::Private => NET_FW_PROFILE2_PRIVATE.0,
            FirewallProfile::Public => NET_FW_PROFILE2_PUBLIC.0,
            FirewallProfile::All => NET_FW_PROFILE2_ALL.0,
        })
        .map_err(|e| e.to_string())?;
        let proto = match entry.protocol.to_ascii_uppercase().as_str() {
            "TCP" => NET_FW_IP_PROTOCOL_TCP.0,
            "UDP" => NET_FW_IP_PROTOCOL_UDP.0,
            _ => NET_FW_IP_PROTOCOL_ANY.0,
        };
        rule.SetProtocol(proto).map_err(|e| e.to_string())?;
        if let Some(raw_port) = &entry.port
            && let Some(port) = sanitize_firewall_port_spec(raw_port)?
        {
            if proto == NET_FW_IP_PROTOCOL_ANY.0 {
                return Err("Specify TCP or UDP protocol when setting a port filter.".to_owned());
            }
            match entry.direction {
                FirewallDirection::Inbound => rule
                    .SetLocalPorts(&BSTR::from(port.as_str()))
                    .map_err(|e| format!("Invalid local port '{port}': {e}"))?,
                FirewallDirection::Outbound => rule
                    .SetRemotePorts(&BSTR::from(port.as_str()))
                    .map_err(|e| format!("Invalid remote port '{port}': {e}"))?,
            }
        }
        rule.SetEnabled(windows::Win32::Foundation::VARIANT_BOOL::from(
            entry.enabled,
        ))
        .map_err(|e| e.to_string())?;
        rules.Add(&rule).map_err(|e| {
            format!("Applying firewall rule requires elevation or policy access: {e}")
        })?;
    }
    Ok(())
}

/// Removes one ShieldPlus-owned rule from Windows Firewall by name.
///
/// # Errors
/// Returns an error if the rule is not ShieldPlus-owned or Windows denies access.
pub fn remove_owned_firewall_rule(rule_name: &str) -> Result<(), String> {
    let _com = ComGuard::init()?;
    let scoped = scoped_rule_name(rule_name);
    // SAFETY: Creates `NetFwPolicy2` and removes only `ShieldPlus - ` prefixed rule name.
    #[allow(unsafe_code)]
    unsafe {
        let policy: INetFwPolicy2 = CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("Windows Firewall API unavailable: {e}"))?;
        let rules = policy.Rules().map_err(|e| e.to_string())?;
        rules
            .Remove(&BSTR::from(scoped.as_str()))
            .map_err(|e| format!("Failed removing ShieldPlus firewall rule: {e}"))?;
    }
    Ok(())
}

/// Rolls back (removes) ONLY ShieldPlus-owned firewall rules, leaving every Windows/GPO/third-party rule untouched.
///
/// # Errors
/// Returns an error if COM fails or removal is denied.
pub fn rollback_owned_firewall_rules() -> Result<usize, String> {
    let owned = list_owned_firewall_rules();
    let mut removed = 0_usize;
    for rule in owned {
        remove_owned_firewall_rule(&rule.name)?;
        removed += 1;
    }
    Ok(removed)
}

#[must_use]
pub fn scoped_rule_name(raw_name: &str) -> String {
    if raw_name.starts_with(OWNED_RULE_PREFIX) {
        raw_name.to_owned()
    } else {
        format!("{OWNED_RULE_PREFIX}{raw_name}")
    }
}

fn extract_owned_rule(rule: &INetFwRule) -> Option<FirewallRuleEntry> {
    // SAFETY: Queries COM properties on a valid `INetFwRule`.
    #[allow(unsafe_code)]
    unsafe {
        let grouping = rule
            .Grouping()
            .ok()
            .map(|b| b.to_string())
            .unwrap_or_default();
        let name = rule.Name().ok().map(|b| b.to_string())?;
        if grouping != OWNED_RULE_GROUP || !name.starts_with(OWNED_RULE_PREFIX) {
            return None;
        }
        let raw_app = rule
            .ApplicationName()
            .ok()
            .map(|b| b.to_string())
            .unwrap_or_default();
        let app = normalize_firewall_application_path(&raw_app).unwrap_or_else(|| "*".to_owned());
        let dir = match rule.Direction().ok() {
            Some(d) if d == NET_FW_RULE_DIR_IN => FirewallDirection::Inbound,
            _ => FirewallDirection::Outbound,
        };
        let action = match rule.Action().ok() {
            Some(a) if a == NET_FW_ACTION_BLOCK => FirewallAction::Block,
            _ => FirewallAction::Allow,
        };
        let profile = match rule.Profiles().ok() {
            Some(p) if p == NET_FW_PROFILE2_DOMAIN.0 => FirewallProfile::Domain,
            Some(p) if p == NET_FW_PROFILE2_PRIVATE.0 => FirewallProfile::Private,
            Some(p) if p == NET_FW_PROFILE2_PUBLIC.0 => FirewallProfile::Public,
            _ => FirewallProfile::All,
        };
        let protocol = match rule.Protocol().ok() {
            Some(p) if p == NET_FW_IP_PROTOCOL_TCP.0 => "TCP".to_owned(),
            Some(p) if p == NET_FW_IP_PROTOCOL_UDP.0 => "UDP".to_owned(),
            _ => "ANY".to_owned(),
        };
        let local_port = rule
            .LocalPorts()
            .ok()
            .map(|b| b.to_string())
            .filter(|p| !p.is_empty() && p != "*");
        let remote_port = rule
            .RemotePorts()
            .ok()
            .map(|b| b.to_string())
            .filter(|p| !p.is_empty() && p != "*");
        let port = match dir {
            FirewallDirection::Outbound => remote_port.or(local_port),
            FirewallDirection::Inbound => local_port.or(remote_port),
        };
        let enabled = rule
            .Enabled()
            .is_ok_and(windows::Win32::Foundation::VARIANT_BOOL::as_bool);

        Some(FirewallRuleEntry {
            id: name.clone(),
            name,
            application_path: app,
            direction: dir,
            action,
            profile,
            protocol,
            port,
            enabled,
            revision: 1,
            owned_by_shieldplus: true,
            applied_in_windows: true,
        })
    }
}

/// Captures observable TCP and UDP endpoints (IPv4 & IPv6) with PID-to-process resolution.
/// Unresolved or exited PIDs are explicitly labelled `"Unknown"` with `identity_verified: false`.
#[must_use]
pub fn list_active_connections(limit: usize) -> Vec<NetworkConnectionEntry> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mut pid_cache: HashMap<u32, (String, Option<String>, bool)> = HashMap::new();
    let mut entries = Vec::new();

    collect_tcp_v4(&mut entries, &mut pid_cache, now, limit);
    collect_tcp_v6(&mut entries, &mut pid_cache, now, limit);
    collect_udp_v4(&mut entries, &mut pid_cache, now, limit);
    collect_udp_v6(&mut entries, &mut pid_cache, now, limit);
    entries.truncate(limit);
    entries
}

fn resolve_pid(
    pid: u32,
    cache: &mut HashMap<u32, (String, Option<String>, bool)>,
) -> (String, Option<String>, bool) {
    if let Some(hit) = cache.get(&pid) {
        return hit.clone();
    }
    let resolved = if pid == 0 {
        ("System Idle Process".to_owned(), None, true)
    } else if pid == 4 {
        ("System".to_owned(), None, true)
    } else {
        query_process_image(pid).map_or_else(
            || ("Unknown".to_owned(), None, false),
            |path| {
                let name = std::path::Path::new(&path)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .map_or_else(|| "Unknown".to_owned(), ToOwned::to_owned);
                (name, Some(path), true)
            },
        )
    };
    cache.insert(pid, resolved.clone());
    resolved
}

fn query_process_image(pid: u32) -> Option<String> {
    // SAFETY: `PROCESS_QUERY_LIMITED_INFORMATION` reads process image path without modifying process.
    #[allow(unsafe_code)]
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let _guard = OwnedProcessHandle(handle);
    let mut buf = vec![0_u16; 1024];
    let mut len = u32::try_from(buf.len()).unwrap_or(1024);
    // SAFETY: `buf` is valid writable UTF-16 buffer of `len` elements.
    #[allow(unsafe_code)]
    let res = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &raw mut len,
        )
    };
    res.ok()?;
    Some(String::from_utf16_lossy(&buf[..len as usize]))
}

fn collect_tcp_v4(
    out: &mut Vec<NetworkConnectionEntry>,
    cache: &mut HashMap<u32, (String, Option<String>, bool)>,
    now: u64,
    limit: usize,
) {
    if out.len() >= limit {
        return;
    }
    let Some(buf) = query_ip_table(|ptr, size| {
        // SAFETY: Queries IPv4 TCP owner-PID table size/data.
        #[allow(unsafe_code)]
        unsafe {
            GetExtendedTcpTable(
                ptr,
                size,
                false,
                u32::from(AF_INET.0),
                TCP_TABLE_OWNER_PID_ALL,
                0,
            )
        }
    }) else {
        return;
    };
    if buf.len() < size_of::<MIB_TCPTABLE_OWNER_PID>() {
        return;
    }
    // SAFETY: Buffer size validated for `u32` `dwNumEntries` header.
    #[allow(unsafe_code)]
    let count = unsafe { buf.as_ptr().cast::<u32>().read_unaligned() } as usize;
    let rows_offset = size_of::<u32>();
    let row_size = size_of::<windows::Win32::NetworkManagement::IpHelper::MIB_TCPROW_OWNER_PID>();
    for idx in 0..count {
        if out.len() >= limit || rows_offset + (idx + 1) * row_size > buf.len() {
            break;
        }
        // SAFETY: Bounds checked above.
        #[allow(unsafe_code)]
        let row = unsafe {
            buf.as_ptr()
                .add(rows_offset + idx * row_size)
                .cast::<windows::Win32::NetworkManagement::IpHelper::MIB_TCPROW_OWNER_PID>()
                .read_unaligned()
        };
        let (process_name, process_path, identity_verified) = resolve_pid(row.dwOwningPid, cache);
        out.push(NetworkConnectionEntry {
            protocol: "TCP".to_owned(),
            local_addr: Ipv4Addr::from(u32::from_be(row.dwLocalAddr)).to_string(),
            local_port: port_from_dw(row.dwLocalPort),
            remote_addr: Some(Ipv4Addr::from(u32::from_be(row.dwRemoteAddr)).to_string()),
            remote_port: Some(port_from_dw(row.dwRemotePort)),
            state: tcp_state_name(row.dwState).to_owned(),
            pid: row.dwOwningPid,
            process_name,
            process_path,
            identity_verified,
            observed_at_unix_seconds: now,
        });
    }
}

fn collect_tcp_v6(
    out: &mut Vec<NetworkConnectionEntry>,
    cache: &mut HashMap<u32, (String, Option<String>, bool)>,
    now: u64,
    limit: usize,
) {
    if out.len() >= limit {
        return;
    }
    let Some(buf) = query_ip_table(|ptr, size| {
        // SAFETY: Queries IPv6 TCP owner-PID table size/data.
        #[allow(unsafe_code)]
        unsafe {
            GetExtendedTcpTable(
                ptr,
                size,
                false,
                u32::from(AF_INET6.0),
                TCP_TABLE_OWNER_PID_ALL,
                0,
            )
        }
    }) else {
        return;
    };
    if buf.len() < size_of::<MIB_TCP6TABLE_OWNER_PID>() {
        return;
    }
    // SAFETY: Buffer size validated above.
    #[allow(unsafe_code)]
    let count = unsafe { buf.as_ptr().cast::<u32>().read_unaligned() } as usize;
    let rows_offset = size_of::<u32>();
    let row_size = size_of::<windows::Win32::NetworkManagement::IpHelper::MIB_TCP6ROW_OWNER_PID>();
    for idx in 0..count {
        if out.len() >= limit || rows_offset + (idx + 1) * row_size > buf.len() {
            break;
        }
        // SAFETY: Bounds checked above.
        #[allow(unsafe_code)]
        let row = unsafe {
            buf.as_ptr()
                .add(rows_offset + idx * row_size)
                .cast::<windows::Win32::NetworkManagement::IpHelper::MIB_TCP6ROW_OWNER_PID>()
                .read_unaligned()
        };
        let (process_name, process_path, identity_verified) = resolve_pid(row.dwOwningPid, cache);
        out.push(NetworkConnectionEntry {
            protocol: "TCPv6".to_owned(),
            local_addr: Ipv6Addr::from(row.ucLocalAddr).to_string(),
            local_port: port_from_dw(row.dwLocalPort),
            remote_addr: Some(Ipv6Addr::from(row.ucRemoteAddr).to_string()),
            remote_port: Some(port_from_dw(row.dwRemotePort)),
            state: tcp_state_name(row.dwState).to_owned(),
            pid: row.dwOwningPid,
            process_name,
            process_path,
            identity_verified,
            observed_at_unix_seconds: now,
        });
    }
}

fn collect_udp_v4(
    out: &mut Vec<NetworkConnectionEntry>,
    cache: &mut HashMap<u32, (String, Option<String>, bool)>,
    now: u64,
    limit: usize,
) {
    if out.len() >= limit {
        return;
    }
    let Some(buf) = query_ip_table(|ptr, size| {
        // SAFETY: Queries IPv4 UDP owner-PID table size/data.
        #[allow(unsafe_code)]
        unsafe {
            GetExtendedUdpTable(
                ptr,
                size,
                false,
                u32::from(AF_INET.0),
                UDP_TABLE_OWNER_PID,
                0,
            )
        }
    }) else {
        return;
    };
    if buf.len() < size_of::<MIB_UDPTABLE_OWNER_PID>() {
        return;
    }
    // SAFETY: Buffer size validated above.
    #[allow(unsafe_code)]
    let count = unsafe { buf.as_ptr().cast::<u32>().read_unaligned() } as usize;
    let rows_offset = size_of::<u32>();
    let row_size = size_of::<windows::Win32::NetworkManagement::IpHelper::MIB_UDPROW_OWNER_PID>();
    for idx in 0..count {
        if out.len() >= limit || rows_offset + (idx + 1) * row_size > buf.len() {
            break;
        }
        // SAFETY: Bounds checked above.
        #[allow(unsafe_code)]
        let row = unsafe {
            buf.as_ptr()
                .add(rows_offset + idx * row_size)
                .cast::<windows::Win32::NetworkManagement::IpHelper::MIB_UDPROW_OWNER_PID>()
                .read_unaligned()
        };
        let (process_name, process_path, identity_verified) = resolve_pid(row.dwOwningPid, cache);
        out.push(NetworkConnectionEntry {
            protocol: "UDP".to_owned(),
            local_addr: Ipv4Addr::from(u32::from_be(row.dwLocalAddr)).to_string(),
            local_port: port_from_dw(row.dwLocalPort),
            remote_addr: None,
            remote_port: None,
            state: "Bound".to_owned(),
            pid: row.dwOwningPid,
            process_name,
            process_path,
            identity_verified,
            observed_at_unix_seconds: now,
        });
    }
}

fn collect_udp_v6(
    out: &mut Vec<NetworkConnectionEntry>,
    cache: &mut HashMap<u32, (String, Option<String>, bool)>,
    now: u64,
    limit: usize,
) {
    if out.len() >= limit {
        return;
    }
    let Some(buf) = query_ip_table(|ptr, size| {
        // SAFETY: Queries IPv6 UDP owner-PID table size/data.
        #[allow(unsafe_code)]
        unsafe {
            GetExtendedUdpTable(
                ptr,
                size,
                false,
                u32::from(AF_INET6.0),
                UDP_TABLE_OWNER_PID,
                0,
            )
        }
    }) else {
        return;
    };
    if buf.len() < size_of::<MIB_UDP6TABLE_OWNER_PID>() {
        return;
    }
    // SAFETY: Buffer size validated above.
    #[allow(unsafe_code)]
    let count = unsafe { buf.as_ptr().cast::<u32>().read_unaligned() } as usize;
    let rows_offset = size_of::<u32>();
    let row_size = size_of::<windows::Win32::NetworkManagement::IpHelper::MIB_UDP6ROW_OWNER_PID>();
    for idx in 0..count {
        if out.len() >= limit || rows_offset + (idx + 1) * row_size > buf.len() {
            break;
        }
        // SAFETY: Bounds checked above.
        #[allow(unsafe_code)]
        let row = unsafe {
            buf.as_ptr()
                .add(rows_offset + idx * row_size)
                .cast::<windows::Win32::NetworkManagement::IpHelper::MIB_UDP6ROW_OWNER_PID>()
                .read_unaligned()
        };
        let (process_name, process_path, identity_verified) = resolve_pid(row.dwOwningPid, cache);
        out.push(NetworkConnectionEntry {
            protocol: "UDPv6".to_owned(),
            local_addr: Ipv6Addr::from(row.ucLocalAddr).to_string(),
            local_port: port_from_dw(row.dwLocalPort),
            remote_addr: None,
            remote_port: None,
            state: "Bound".to_owned(),
            pid: row.dwOwningPid,
            process_name,
            process_path,
            identity_verified,
            observed_at_unix_seconds: now,
        });
    }
}

fn query_ip_table(mut call: impl FnMut(Option<*mut c_void>, *mut u32) -> u32) -> Option<Vec<u8>> {
    let mut size = 0_u32;
    let code = call(None, &raw mut size);
    if code != ERROR_INSUFFICIENT_BUFFER.0 && code != 0 {
        return None;
    }
    let mut buf = vec![0_u8; size.max(1024) as usize];
    let mut actual_size = u32::try_from(buf.len()).unwrap_or(u32::MAX);
    let second = call(
        Some(buf.as_mut_ptr().cast::<c_void>()),
        &raw mut actual_size,
    );
    if second == ERROR_INSUFFICIENT_BUFFER.0 {
        buf.resize(actual_size as usize, 0);
        let third = call(
            Some(buf.as_mut_ptr().cast::<c_void>()),
            &raw mut actual_size,
        );
        if third != 0 {
            return None;
        }
    } else if second != 0 {
        return None;
    }
    Some(buf)
}

fn port_from_dw(port: u32) -> u16 {
    let low = u16::try_from(port & 0xFFFF).unwrap_or(0);
    u16::from_be(low)
}

fn tcp_state_name(state: u32) -> &'static str {
    match state {
        1 => "Closed",
        2 => "Listen",
        3 => "SynSent",
        4 => "SynReceived",
        5 => "Established",
        6 => "FinWait1",
        7 => "FinWait2",
        8 => "CloseWait",
        9 => "Closing",
        10 => "LastAck",
        11 => "TimeWait",
        12 => "DeleteTcb",
        _ => "Unknown",
    }
}

struct OwnedProcessHandle(HANDLE);

impl Drop for OwnedProcessHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: Handle is exclusively owned.
            #[allow(unsafe_code)]
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}
