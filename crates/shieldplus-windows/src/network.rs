use std::{
    collections::HashMap,
    ffi::c_void,
    net::{Ipv4Addr, Ipv6Addr},
    time::{SystemTime, UNIX_EPOCH},
};

use shieldplus_contracts::network::{
    FirewallAction, FirewallDirection, FirewallProfile, FirewallProfileStatus, FirewallRuleEntry,
    NetworkConnectionEntry,
};
use windows::{
    Win32::{
        Foundation::{CloseHandle, ERROR_INSUFFICIENT_BUFFER, HANDLE, RPC_E_CHANGED_MODE},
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
                OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
                QueryFullProcessImageNameW,
            },
            Variant::VARIANT,
        },
    },
    core::{BSTR, Interface, PWSTR},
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

/// Lists `ShieldPlus`-owned rules (`Grouping == "ShieldPlus"` and `"ShieldPlus - "` prefix).
#[must_use]
pub fn list_owned_firewall_rules() -> Vec<FirewallRuleEntry> {
    let Ok(_com) = ComGuard::init() else {
        return Vec::new();
    };
    // SAFETY: Creates `NetFwPolicy2` COM instance.
    #[allow(unsafe_code)]
    let Ok(policy): Result<INetFwPolicy2, _> =
        (unsafe { CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER) })
    else {
        return Vec::new();
    };
    // SAFETY: Reads `Rules` collection from valid `INetFwPolicy2`.
    #[allow(unsafe_code)]
    let Ok(rules) = (unsafe { policy.Rules() }) else {
        return Vec::new();
    };
    // SAFETY: Obtains `IEnumVARIANT` from `INetFwRules::_NewEnum`.
    #[allow(unsafe_code)]
    let Ok(enum_unk) = (unsafe { rules._NewEnum() }) else {
        return Vec::new();
    };
    let Ok(enum_var): Result<windows::Win32::System::Ole::IEnumVARIANT, _> = enum_unk.cast() else {
        return Vec::new();
    };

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
    owned
}

/// Applies or updates a ShieldPlus-owned firewall rule in Windows Firewall.
/// Never touches foreign rules or Group Policy rules.
///
/// # Errors
/// Returns an error when COM fails or the caller lacks Windows administrator privileges.
pub fn apply_owned_firewall_rule(entry: &FirewallRuleEntry) -> Result<(), String> {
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
        if !entry.application_path.is_empty() {
            rule.SetApplicationName(&BSTR::from(entry.application_path.as_str()))
                .map_err(|e| e.to_string())?;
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
        if let Some(port) = &entry.port
            && !port.is_empty()
            && proto != NET_FW_IP_PROTOCOL_ANY.0
        {
            let _ = rule.SetLocalPorts(&BSTR::from(port.as_str()));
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
        let app = rule
            .ApplicationName()
            .ok()
            .map(|b| b.to_string())
            .unwrap_or_default();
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
        let port = rule
            .LocalPorts()
            .ok()
            .map(|b| b.to_string())
            .filter(|p| !p.is_empty() && p != "*");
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
