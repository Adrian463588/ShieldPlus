use std::{
    collections::HashSet,
    ffi::c_void,
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use shieldplus_contracts::{
    privacy::{
        MediaDeviceKind, MediaPrivacyEntry, MitigationCheck, MitigationState, PrivacyAuditReport,
    },
    utilities::{
        DiskHealthMetric, DriverInventoryItem, HardwareMetrics, RecycleBinInfo, RecycleBinOutcome,
        SoftwareInventoryItem, StartupItem, WindowsUpdateItem, WindowsUpdateReport,
    },
};
use windows::{
    Win32::{
        Devices::DeviceAndDriverInstallation::{
            DIGCF_ALLCLASSES, DIGCF_PRESENT, HDEVINFO, SP_DEVINFO_DATA, SPDRP_DEVICEDESC,
            SPDRP_DRIVER, SPDRP_MFG, SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo,
            SetupDiGetClassDevsW, SetupDiGetDeviceRegistryPropertyW,
        },
        Foundation::{
            ERROR_INSUFFICIENT_BUFFER, ERROR_NO_MORE_ITEMS, FILETIME, RPC_E_CHANGED_MODE,
        },
        Graphics::Dxgi::{CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1},
        System::{
            Com::{
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
                CoUninitialize,
            },
            Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
            Registry::{
                HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, KEY_WRITE,
                REG_BINARY, REG_DWORD, REG_QWORD, REG_SZ, REG_VALUE_TYPE, RegCloseKey,
                RegEnumKeyExW, RegEnumValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
            },
            Services::{
                GetServiceDirectory, SERVICE_STATUS_HANDLE, ServiceDirectoryPersistentState,
            },
            SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
            Threading::{
                GetCurrentProcess, GetProcessMitigationPolicy, GetSystemTimes, ProcessASLRPolicy,
                ProcessControlFlowGuardPolicy, ProcessDEPPolicy,
            },
            UpdateAgent::{IUpdateSession, UpdateSession},
        },
        UI::Shell::{
            QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHERB_NOCONFIRMATION,
            SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHEmptyRecycleBinW, SHQUERYRBINFO,
            SHQueryRecycleBinW, SHQueryUserNotificationState,
        },
    },
    core::{BSTR, PCWSTR, PWSTR},
};

use crate::{
    from_wide_nul,
    fs::{detect_media_kind, enumerate_fixed_drives, query_disk_space},
    wide_null,
};

const WINDOWS_EPOCH_DIFF_100NS: u64 = 116_444_736_000_000_000;

/// Queries battery state (`Some(true)` on battery, `Some(false)` on AC, `None` unknown)
/// and whether a fullscreen / gaming / presentation mode app is currently active.
#[must_use]
pub fn query_power_and_gaming_state() -> (Option<bool>, bool) {
    let mut power = SYSTEM_POWER_STATUS::default();
    // SAFETY: `power` is valid stack storage.
    #[allow(unsafe_code)]
    let on_battery = if unsafe { GetSystemPowerStatus(&raw mut power) }.is_ok() {
        match power.ACLineStatus {
            0 => Some(true),
            1 => Some(false),
            _ => None,
        }
    } else {
        None
    };

    // SAFETY: Queries Windows user notification state (fullscreen D3D / presentation / busy).
    #[allow(unsafe_code)]
    let fullscreen = unsafe { SHQueryUserNotificationState() }.is_ok_and(|state| {
        state == QUNS_RUNNING_D3D_FULL_SCREEN
            || state == QUNS_PRESENTATION_MODE
            || state == QUNS_BUSY
    });

    (on_battery, fullscreen)
}

/// Queries the SCM-managed persistent state directory for an active Windows service handle.
#[must_use]
pub fn query_service_state_directory(raw_status_handle: *mut c_void) -> Option<PathBuf> {
    if raw_status_handle.is_null() {
        return None;
    }
    let h_status = SERVICE_STATUS_HANDLE(raw_status_handle);
    let mut needed = 0_u32;
    // SAFETY: Queries required UTF-16 buffer length for the registered `SERVICE_STATUS_HANDLE`.
    #[allow(unsafe_code)]
    let err = unsafe {
        GetServiceDirectory(
            h_status,
            ServiceDirectoryPersistentState,
            None,
            &raw mut needed,
        )
    };
    if (err != ERROR_INSUFFICIENT_BUFFER.0 && err != 0) || needed == 0 {
        return None;
    }
    let mut buf = vec![0_u16; needed as usize];
    // SAFETY: `buf` is allocated with `needed` UTF-16 characters as reported by `GetServiceDirectory`.
    #[allow(unsafe_code)]
    let err2 = unsafe {
        GetServiceDirectory(
            h_status,
            ServiceDirectoryPersistentState,
            Some(&mut buf),
            &raw mut needed,
        )
    };
    if err2 != 0 {
        return None;
    }
    let text = from_wide_nul(&buf);
    (!text.is_empty()).then(|| PathBuf::from(text))
}

/// Reads documented Windows desktop capability consent & last-used telemetry for camera and microphone.
/// Never captures audio/video; unavailable fields are marked `None`/`Unknown`.
#[must_use]
pub fn read_camera_mic_telemetry() -> PrivacyAuditReport {
    let mut entries = Vec::new();
    let mut camera_apps = 0_u64;
    let mut mic_apps = 0_u64;
    let mut active_camera_count = 0_u64;
    let mut active_microphone_count = 0_u64;

    for (subkey, kind) in [
        (
            r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\webcam",
            MediaDeviceKind::Camera,
        ),
        (
            r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone",
            MediaDeviceKind::Microphone,
        ),
    ] {
        for app in enum_subkeys(HKEY_CURRENT_USER, subkey) {
            if app == "NonPackaged" {
                let np_key = format!(r"{subkey}\NonPackaged");
                for np_app in enum_subkeys(HKEY_CURRENT_USER, &np_key) {
                    let full = format!(r"{np_key}\{np_app}");
                    let entry = read_consent_entry(kind, &np_app, &full);
                    if kind == MediaDeviceKind::Camera {
                        camera_apps += 1;
                        if entry.currently_in_use {
                            active_camera_count += 1;
                        }
                    } else {
                        mic_apps += 1;
                        if entry.currently_in_use {
                            active_microphone_count += 1;
                        }
                    }
                    entries.push(entry);
                }
                continue;
            }
            let full = format!(r"{subkey}\{app}");
            let entry = read_consent_entry(kind, &app, &full);
            if kind == MediaDeviceKind::Camera {
                camera_apps += 1;
                if entry.currently_in_use {
                    active_camera_count += 1;
                }
            } else {
                mic_apps += 1;
                if entry.currently_in_use {
                    active_microphone_count += 1;
                }
            }
            entries.push(entry);
        }
    }

    entries.sort_by_key(|entry| std::cmp::Reverse(entry.last_used_unix_seconds));
    entries.truncate(100);

    PrivacyAuditReport {
        camera_apps,
        microphone_apps: mic_apps,
        active_camera_count,
        active_microphone_count,
        entries,
        telemetry_coverage: "Windows CapabilityAccessManager (current user ConsentStore)"
            .to_owned(),
        limitations: "Shows Windows permission state and last-used timestamps only; ShieldPlus never captures audio/video or blocks hardware streams at kernel level."
            .to_owned(),
    }
}

fn read_consent_entry(kind: MediaDeviceKind, raw_name: &str, key_path: &str) -> MediaPrivacyEntry {
    let allowed = read_reg_string(HKEY_CURRENT_USER, key_path, "Value")
        .map(|v| v.eq_ignore_ascii_case("Allow"));
    let start = read_reg_qword(HKEY_CURRENT_USER, key_path, "LastUsedTimeStart");
    let stop = read_reg_qword(HKEY_CURRENT_USER, key_path, "LastUsedTimeStop");
    let currently_in_use = matches!((start, stop), (Some(s), Some(0)) if s > 0);
    let last_used_unix_seconds = start.and_then(|ft| {
        if ft == 0 {
            None
        } else {
            Some(
                ft.saturating_sub(WINDOWS_EPOCH_DIFF_100NS)
                    .checked_div(10_000_000)
                    .unwrap_or(0),
            )
        }
    });
    let app_name = raw_name
        .replace('#', "\\")
        .rsplit('\\')
        .next()
        .unwrap_or(raw_name)
        .to_owned();

    MediaPrivacyEntry {
        device_kind: kind,
        app_id: raw_name.to_owned(),
        app_name,
        allowed,
        last_used_unix_seconds,
        currently_in_use,
        source: "Windows Privacy ConsentStore".to_owned(),
    }
}

/// Reads Windows OS version/build and installed applications inventory from Uninstall keys (read-only).
#[must_use]
pub fn read_os_and_installed_software() -> (String, String, Vec<(String, String)>) {
    let product_name = read_reg_string(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "ProductName",
    )
    .unwrap_or_else(|| "Windows".to_owned());
    let display_version = read_reg_string(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "DisplayVersion",
    )
    .unwrap_or_else(|| "Unknown".to_owned());
    let build = read_reg_string(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuildNumber",
    )
    .unwrap_or_else(|| "Unknown".to_owned());

    let mut apps = Vec::new();
    for (hive, path) in [
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
        (
            HKEY_CURRENT_USER,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
    ] {
        for sub in enum_subkeys(hive, path) {
            let full = format!(r"{path}\{sub}");
            if let Some(name) = read_reg_string(hive, &full, "DisplayName") {
                let version = read_reg_string(hive, &full, "DisplayVersion")
                    .unwrap_or_else(|| "Unknown".to_owned());
                apps.push((name, version));
            }
        }
    }
    apps.sort();
    apps.dedup();
    (format!("{product_name} {display_version}"), build, apps)
}

#[repr(C)]
#[derive(Default)]
struct DepPolicy {
    flags: u32,
    permanent: u8,
    _pad: [u8; 3],
}

/// Audits supported Windows exploit mitigation and security posture flags (read-only).
#[must_use]
pub fn audit_exploit_mitigations() -> Vec<MitigationCheck> {
    let mut checks = vec![
        check_reg_mitigation(
            "UEFI Secure Boot",
            r"SYSTEM\CurrentControlSet\Control\SecureBoot\State",
            "UEFISecureBootEnabled",
            "Windows SecureBoot state",
            "Verified read-only from HKLM SecureBoot state.",
        ),
        check_reg_mitigation(
            "Memory Integrity (HVCI)",
            r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity",
            "Enabled",
            "Windows DeviceGuard HVCI policy",
            "ShieldPlus never disables HVCI or Secure Boot.",
        ),
        check_defender_read_only(),
    ];
    checks.extend(check_process_mitigations());
    checks
}

fn check_reg_mitigation(
    name: &str,
    path: &str,
    val: &str,
    source: &str,
    detail: &str,
) -> MitigationCheck {
    let state = match read_reg_dword(HKEY_LOCAL_MACHINE, path, val) {
        Some(1) => MitigationState::Enabled,
        Some(0) => MitigationState::Disabled,
        _ => MitigationState::Unknown,
    };
    MitigationCheck {
        name: name.to_owned(),
        state,
        source: source.to_owned(),
        detail: detail.to_owned(),
    }
}

fn check_defender_read_only() -> MitigationCheck {
    let disabled = read_reg_dword(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Microsoft\Windows Defender\Real-Time Protection",
        "DisableRealtimeMonitoring",
    );
    MitigationCheck {
        name: "Microsoft Defender".to_owned(),
        state: match disabled {
            Some(1) => MitigationState::Disabled,
            Some(0) | None => MitigationState::Enabled,
            _ => MitigationState::Unknown,
        },
        source: "Windows Security / Defender status (read-only)".to_owned(),
        detail: "ShieldPlus leaves Microsoft Defender enabled.".to_owned(),
    }
}

fn check_process_mitigations() -> Vec<MitigationCheck> {
    let mut dep = DepPolicy::default();
    // SAFETY: Queries DEP mitigation flags of current process safely.
    #[allow(unsafe_code)]
    let dep_ok = unsafe {
        GetProcessMitigationPolicy(
            GetCurrentProcess(),
            ProcessDEPPolicy,
            (&raw mut dep).cast::<c_void>(),
            size_of_val(&dep),
        )
    };
    let mut aslr_flags = 0_u32;
    // SAFETY: Queries ASLR mitigation flags of current process safely.
    #[allow(unsafe_code)]
    let aslr_ok = unsafe {
        GetProcessMitigationPolicy(
            GetCurrentProcess(),
            ProcessASLRPolicy,
            (&raw mut aslr_flags).cast::<c_void>(),
            size_of_val(&aslr_flags),
        )
    };
    let mut cfg_flags = 0_u32;
    // SAFETY: Queries Control Flow Guard mitigation flags of current process safely.
    #[allow(unsafe_code)]
    let cfg_ok = unsafe {
        GetProcessMitigationPolicy(
            GetCurrentProcess(),
            ProcessControlFlowGuardPolicy,
            (&raw mut cfg_flags).cast::<c_void>(),
            size_of_val(&cfg_flags),
        )
    };
    vec![
        MitigationCheck {
            name: "Data Execution Prevention (DEP)".to_owned(),
            state: if dep_ok.is_ok() && (dep.flags & 1) != 0 {
                MitigationState::Enabled
            } else {
                MitigationState::Unknown
            },
            source: "GetProcessMitigationPolicy".to_owned(),
            detail: "Process DEP enforcement policy.".to_owned(),
        },
        MitigationCheck {
            name: "Address Space Layout Randomization (ASLR)".to_owned(),
            state: if aslr_ok.is_ok() && (aslr_flags & 0b11) != 0 {
                MitigationState::Enabled
            } else {
                MitigationState::Unknown
            },
            source: "GetProcessMitigationPolicy".to_owned(),
            detail: "Bottom-up / high-entropy ASLR status.".to_owned(),
        },
        MitigationCheck {
            name: "Control Flow Guard (CFG)".to_owned(),
            state: if cfg_ok.is_ok() && (cfg_flags & 1) != 0 {
                MitigationState::Enabled
            } else {
                MitigationState::Unknown
            },
            source: "GetProcessMitigationPolicy".to_owned(),
            detail: "Indirect-call target validation.".to_owned(),
        },
    ]
}

/// Lists user startup entries (`HKCU\...\Run` and Startup folder) along with reversible enable/disable state.
#[must_use]
pub fn list_startup_items() -> Vec<StartupItem> {
    let mut items = Vec::new();
    let run_key = r"Software\Microsoft\Windows\CurrentVersion\Run";
    let approved_key = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    let approved = enum_values_binary(HKEY_CURRENT_USER, approved_key);

    for (name, command) in enum_string_values(HKEY_CURRENT_USER, run_key) {
        let enabled = approved
            .get(&name)
            .is_none_or(|bytes| bytes.first().copied().unwrap_or(2) % 2 == 0);
        let impact = classify_startup_impact(&command);
        items.push(StartupItem {
            id: format!("hkcu-run:{name}"),
            name,
            command,
            publisher: None,
            location: "Registry (Current User Run)".to_owned(),
            enabled,
            reversible: true,
            impact_hint: Some(impact),
        });
    }

    if let Some(appdata) = std::env::var_os("APPDATA") {
        let startup_dir =
            PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs\Startup");
        if let Ok(entries) = std::fs::read_dir(&startup_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if name.eq_ignore_ascii_case("desktop.ini") {
                        continue;
                    }
                    let cmd = path.to_string_lossy().into_owned();
                    let impact = classify_startup_impact(&cmd);
                    items.push(StartupItem {
                        id: format!("startup-folder:{name}"),
                        name,
                        command: cmd,
                        publisher: None,
                        location: "User Startup Folder".to_owned(),
                        enabled: true,
                        reversible: false,
                        impact_hint: Some(impact),
                    });
                }
            }
        }
    }
    items
}

fn classify_startup_impact(command: &str) -> String {
    let lower = command.to_ascii_lowercase();
    if lower.contains("electron")
        || lower.contains("teams")
        || lower.contains("discord")
        || lower.contains("steam")
        || lower.contains("chrome")
        || lower.contains("edge")
        || lower.contains("onedrive")
    {
        "High".to_owned()
    } else if lower.contains("updater") || lower.contains("helper") || lower.contains("tray") {
        "Medium".to_owned()
    } else {
        "Low".to_owned()
    }
}

/// Captures read-only Win32 CPU/memory/disk and DXGI GPU telemetry (`E13-F04`).
/// Thermal sensors not safely exposed in user-mode Win32 APIs stay `None` (`temp_status = "Unknown"`).
#[must_use]
pub fn query_hardware_metrics() -> HardwareMetrics {
    let captured_at_unix_seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());

    let cpu_usage_percent = sample_cpu_percent();

    let mut mem = MEMORYSTATUSEX {
        dwLength: u32::try_from(size_of::<MEMORYSTATUSEX>()).unwrap_or(64),
        dwMemoryLoad: 0,
        ullTotalPhys: 0,
        ullAvailPhys: 0,
        ullTotalPageFile: 0,
        ullAvailPageFile: 0,
        ullTotalVirtual: 0,
        ullAvailVirtual: 0,
        ullAvailExtendedVirtual: 0,
    };
    // SAFETY: `mem.dwLength` matches `size_of::<MEMORYSTATUSEX>()`.
    #[allow(unsafe_code)]
    let mem_ok = unsafe { GlobalMemoryStatusEx(&raw mut mem) }.is_ok();
    let (memory_total_bytes, memory_available_bytes, memory_used_percent) = if mem_ok {
        (
            mem.ullTotalPhys,
            mem.ullAvailPhys,
            u8::try_from(mem.dwMemoryLoad.min(100)).unwrap_or(0),
        )
    } else {
        (0, 0, 0)
    };

    let (gpu_name, gpu_vram_bytes) = query_primary_gpu();
    let disks = enumerate_fixed_drives()
        .into_iter()
        .filter_map(|drive| {
            let (total_bytes, free_bytes) = query_disk_space(&drive)?;
            let used_bytes = total_bytes.saturating_sub(free_bytes);
            let used_percent = total_bytes
                .checked_div(100)
                .and_then(|step| used_bytes.checked_div(step.max(1)))
                .and_then(|pct| u8::try_from(pct.min(100)).ok())
                .unwrap_or(0);
            let drive_str = drive.to_string_lossy().into_owned();
            let drive_letter = drive_str.trim_end_matches('\\').to_owned();
            Some(DiskHealthMetric {
                drive_letter: drive_letter.clone(),
                label: format!("Local Disk ({drive_letter})"),
                total_bytes,
                free_bytes,
                used_percent,
                media_kind: detect_media_kind(&drive),
            })
        })
        .collect();

    HardwareMetrics {
        captured_at_unix_seconds,
        cpu_usage_percent,
        memory_total_bytes,
        memory_available_bytes,
        memory_used_percent,
        gpu_name,
        gpu_vram_bytes,
        cpu_temp_celsius: None,
        temp_status: "Unknown".to_owned(),
        temp_note: "CPU and GPU temperature sensors are marked Unknown because ShieldPlus avoids unverified kernel drivers in user mode."
            .to_owned(),
        disks,
    }
}

fn read_cpu_ticks() -> Option<(u64, u64, u64)> {
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: Output pointers point to aligned stack `FILETIME` structs.
    #[allow(unsafe_code)]
    unsafe {
        GetSystemTimes(
            Some(&raw mut idle),
            Some(&raw mut kernel),
            Some(&raw mut user),
        )
        .ok()?;
    }
    let to_u64 = |ft: FILETIME| (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime);
    Some((to_u64(idle), to_u64(kernel), to_u64(user)))
}

fn sample_cpu_percent() -> Option<u8> {
    let (idle0, kernel0, user0) = read_cpu_ticks()?;
    std::thread::sleep(Duration::from_millis(80));
    let (idle1, kernel1, user1) = read_cpu_ticks()?;
    let idle_delta = idle1.saturating_sub(idle0);
    let total_delta = kernel1
        .saturating_sub(kernel0)
        .saturating_add(user1.saturating_sub(user0));
    if total_delta == 0 {
        return Some(0);
    }
    let busy = total_delta.saturating_sub(idle_delta);
    let pct = busy.saturating_mul(100) / total_delta;
    u8::try_from(pct.min(100)).ok()
}

fn query_primary_gpu() -> (Option<String>, Option<u64>) {
    // SAFETY: Standard read-only DXGI adapter enumeration.
    #[allow(unsafe_code)]
    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else {
        return (None, None);
    };

    let mut best: Option<(String, u64, bool)> = None;
    for index in 0..8_u32 {
        // SAFETY: `index` enumerates adapters sequentially until DXGI returns NotFound.
        #[allow(unsafe_code)]
        let Ok(adapter) = (unsafe { factory.EnumAdapters1(index) }) else {
            break;
        };
        // SAFETY: `adapter` is a valid COM interface returned by `EnumAdapters1`.
        #[allow(unsafe_code)]
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
            continue;
        };
        let is_software =
            (desc.Flags & u32::try_from(DXGI_ADAPTER_FLAG_SOFTWARE.0).unwrap_or(2)) != 0;
        let name = from_wide_nul(&desc.Description);
        let vram = u64::try_from(desc.DedicatedVideoMemory).unwrap_or(0);
        let should_replace = match &best {
            None => true,
            Some((_, best_vram, best_soft)) => !is_software && (*best_soft || vram > *best_vram),
        };
        if should_replace && !name.is_empty() {
            best = Some((name, vram, is_software));
        }
    }
    best.map_or((None, None), |(name, vram, _)| (Some(name), Some(vram)))
}

/// Queries total item count and size inside the Windows Recycle Bin (`E13-F01`).
#[must_use]
pub fn query_recycle_bin() -> RecycleBinInfo {
    let mut info = SHQUERYRBINFO {
        cbSize: u32::try_from(size_of::<SHQUERYRBINFO>()).unwrap_or(24),
        i64Size: 0,
        i64NumItems: 0,
    };
    // SAFETY: `info.cbSize` is initialized and `pszRootPath` NULL queries all drives.
    #[allow(unsafe_code)]
    match unsafe { SHQueryRecycleBinW(PCWSTR::null(), &raw mut info) } {
        Ok(()) => RecycleBinInfo {
            item_count: u64::try_from(info.i64NumItems.max(0)).unwrap_or(0),
            total_bytes: u64::try_from(info.i64Size.max(0)).unwrap_or(0),
            error: None,
        },
        Err(err) => RecycleBinInfo {
            item_count: 0,
            total_bytes: 0,
            error: Some(format!("Failed querying Recycle Bin: {err}")),
        },
    }
}

/// Permanently empties the Windows Recycle Bin across fixed volumes (`E13-F01`).
/// Callers MUST enforce explicit user confirmation before invoking this adapter.
///
/// # Errors
/// Returns an error message if Windows refuses or fails to empty the Recycle Bin.
pub fn empty_recycle_bin() -> Result<RecycleBinOutcome, String> {
    let before = query_recycle_bin();
    if let Some(err) = before.error {
        return Err(err);
    }
    if before.item_count == 0 && before.total_bytes == 0 {
        return Ok(RecycleBinOutcome {
            deleted_items: 0,
            freed_bytes: 0,
            note: "Recycle Bin is already empty.".to_owned(),
        });
    }
    // SAFETY: Invoked silently (`SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND`)
    // only after interactive UI and service confirmation gates passed.
    #[allow(unsafe_code)]
    unsafe {
        SHEmptyRecycleBinW(
            None,
            PCWSTR::null(),
            SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
        )
    }
    .map_err(|err| format!("Failed emptying Recycle Bin: {err}"))?;

    Ok(RecycleBinOutcome {
        deleted_items: before.item_count,
        freed_bytes: before.total_bytes,
        note: format!(
            "Emptied {} Recycle Bin item(s), freeing {} byte(s).",
            before.item_count, before.total_bytes
        ),
    })
}

/// Enumerates installed software from HKLM (64/32-bit) and HKCU Uninstall keys with publisher metadata (`E13-F05`).
#[must_use]
pub fn read_installed_software_detailed() -> Vec<SoftwareInventoryItem> {
    let mut items = Vec::new();
    let mut seen = HashSet::new();

    for (hive, path, hive_label) in [
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            "HKLM (64-bit)",
        ),
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
            "HKLM (32-bit)",
        ),
        (
            HKEY_CURRENT_USER,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            "HKCU",
        ),
    ] {
        for sub in enum_subkeys(hive, path) {
            let full = format!(r"{path}\{sub}");
            let Some(name) = read_reg_string(hive, &full, "DisplayName") else {
                continue;
            };
            if name.trim().is_empty() {
                continue;
            }
            let version = read_reg_string(hive, &full, "DisplayVersion");
            let publisher = read_reg_string(hive, &full, "Publisher");
            let install_date = read_reg_string(hive, &full, "InstallDate");
            let estimated_size_kb = read_reg_dword(hive, &full, "EstimatedSize").map(u64::from);
            let dedup_key = format!(
                "{}|{}",
                name.to_ascii_lowercase(),
                version.as_deref().unwrap_or("")
            );
            if seen.insert(dedup_key) {
                items.push(SoftwareInventoryItem {
                    name,
                    version,
                    publisher,
                    install_date,
                    estimated_size_kb,
                    source_hive: hive_label.to_owned(),
                });
            }
        }
    }

    items.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
    });
    items.truncate(500);
    items
}

/// Toggles a reversible `HKCU\...\Run` startup entry via `StartupApproved\Run` without deleting the command.
///
/// # Errors
/// Returns an error if the entry is non-reversible or Windows denies registry write access.
pub fn set_startup_item_enabled(id: &str, enabled: bool) -> Result<(), String> {
    let Some(name) = id.strip_prefix("hkcu-run:") else {
        return Err("Only current-user Run entries support reversible toggling.".to_owned());
    };
    let approved_key = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    let wide_key = wide_null(approved_key);
    let mut hkey = HKEY::default();
    // SAFETY: Opens existing HKCU `StartupApproved\Run` key for write.
    #[allow(unsafe_code)]
    let open = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(wide_key.as_ptr()),
            Some(0),
            KEY_READ | KEY_SET_VALUE | KEY_WRITE,
            &raw mut hkey,
        )
    };
    if open.is_err() {
        return Err("Unable to open StartupApproved registry key.".to_owned());
    }
    let _guard = OwnedRegKey(hkey);

    // 12-byte StartupApproved payload: byte[0] = 0x02 (enabled) or 0x03 (disabled), remaining bytes 0.
    let mut payload = [0_u8; 12];
    payload[0] = if enabled { 0x02 } else { 0x03 };
    let wide_name = wide_null(name);
    // SAFETY: Writes 12-byte binary flag to `StartupApproved\Run` for `name`.
    #[allow(unsafe_code)]
    let write = unsafe {
        RegSetValueExW(
            hkey,
            PCWSTR(wide_name.as_ptr()),
            Some(0),
            REG_BINARY,
            Some(&payload),
        )
    };
    if write.is_err() {
        return Err("Failed updating startup item approval state.".to_owned());
    }
    Ok(())
}

/// Enumerates present Windows devices and their installed driver provider/version via `SetupAPI`.
#[must_use]
pub fn list_drivers(limit: usize) -> Vec<DriverInventoryItem> {
    let mut drivers = Vec::new();
    // SAFETY: `SetupDiGetClassDevsW` enumerates present devices across all device classes.
    #[allow(unsafe_code)]
    let dev_info =
        unsafe { SetupDiGetClassDevsW(None, None, None, DIGCF_PRESENT | DIGCF_ALLCLASSES) };
    let Ok(dev_info) = dev_info else {
        return drivers;
    };
    let _guard = OwnedDevInfo(dev_info);

    let mut index = 0_u32;
    loop {
        if drivers.len() >= limit {
            break;
        }
        let mut dev_data = SP_DEVINFO_DATA {
            cbSize: u32::try_from(size_of::<SP_DEVINFO_DATA>()).unwrap_or(0),
            ..SP_DEVINFO_DATA::default()
        };
        // SAFETY: `dev_info` is a valid device information set; `dev_data` has `cbSize` initialized.
        #[allow(unsafe_code)]
        let ok = unsafe { SetupDiEnumDeviceInfo(dev_info, index, &raw mut dev_data) };
        if let Err(err) = ok {
            if err.code() == ERROR_NO_MORE_ITEMS.to_hresult() {
                break;
            }
            index += 1;
            continue;
        }
        index += 1;

        let Some(driver_key) = query_dev_reg_prop(dev_info, &dev_data, SPDRP_DRIVER) else {
            continue;
        };
        let device_name = query_dev_reg_prop(dev_info, &dev_data, SPDRP_DEVICEDESC)
            .unwrap_or_else(|| "Unknown device".to_owned());
        let manufacturer = query_dev_reg_prop(dev_info, &dev_data, SPDRP_MFG)
            .unwrap_or_else(|| "Unknown".to_owned());

        let class_path = format!(r"SYSTEM\CurrentControlSet\Control\Class\{driver_key}");
        let provider = read_reg_string(HKEY_LOCAL_MACHINE, &class_path, "ProviderName")
            .unwrap_or_else(|| manufacturer.clone());
        let driver_version = read_reg_string(HKEY_LOCAL_MACHINE, &class_path, "DriverVersion")
            .unwrap_or_else(|| "Unknown".to_owned());
        let driver_date = read_reg_string(HKEY_LOCAL_MACHINE, &class_path, "DriverDate");
        let inf_name = read_reg_string(HKEY_LOCAL_MACHINE, &class_path, "InfPath");

        drivers.push(DriverInventoryItem {
            device_name,
            manufacturer,
            provider,
            driver_version,
            driver_date,
            inf_name,
            signed: None,
        });
    }
    drivers
}

/// Queries applicable Windows updates via the official Windows Update Agent (`IUpdateSession` COM).
/// Never forces reboots or modifies WSUS/GPO settings.
#[must_use]
pub fn query_windows_updates() -> WindowsUpdateReport {
    // SAFETY: Initializes COM apartment for WUA session.
    #[allow(unsafe_code)]
    let com_hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let should_uninit = com_hr.is_ok();
    if com_hr.is_err() && com_hr != RPC_E_CHANGED_MODE {
        return WindowsUpdateReport {
            source: "Windows Update Agent".to_owned(),
            reboot_pending: false,
            updates: Vec::new(),
            error: Some(format!("COM initialization failed: {com_hr}")),
        };
    }

    let result = query_wua_inner();
    if should_uninit {
        // SAFETY: Balances `CoInitializeEx` on this thread.
        #[allow(unsafe_code)]
        unsafe {
            CoUninitialize();
        }
    }
    result
}

fn query_wua_inner() -> WindowsUpdateReport {
    let reboot_pending = read_reg_string(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired",
        "",
    )
    .is_some()
        || !enum_subkeys(
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired",
        )
        .is_empty();

    // SAFETY: Instantiates `UpdateSession` COM class.
    #[allow(unsafe_code)]
    let session: Result<IUpdateSession, _> =
        unsafe { CoCreateInstance(&UpdateSession, None, CLSCTX_INPROC_SERVER) };
    let Ok(session) = session else {
        return WindowsUpdateReport {
            source: "Windows Update Agent (COM)".to_owned(),
            reboot_pending,
            updates: Vec::new(),
            error: Some("Windows Update Agent COM session unavailable.".to_owned()),
        };
    };

    // SAFETY: Creates `IUpdateSearcher` from valid session.
    #[allow(unsafe_code)]
    let Ok(searcher) = (unsafe { session.CreateUpdateSearcher() }) else {
        return WindowsUpdateReport {
            source: "Windows Update Agent (COM)".to_owned(),
            reboot_pending,
            updates: Vec::new(),
            error: Some("Unable to create Windows Update searcher.".to_owned()),
        };
    };

    // SAFETY: Searches local/cached/online applicable uninstalled non-hidden updates.
    #[allow(unsafe_code)]
    let search_res = unsafe { searcher.Search(&BSTR::from("IsInstalled=0 and IsHidden=0")) };
    let search_res = match search_res {
        Ok(r) => r,
        Err(err) => {
            return WindowsUpdateReport {
                source: "Windows Update Agent (COM)".to_owned(),
                reboot_pending,
                updates: Vec::new(),
                error: Some(format!(
                    "Windows Update query failed (offline or policy restricted): {err}"
                )),
            };
        }
    };

    let mut updates = Vec::new();
    // SAFETY: Queries `Updates` collection from valid `ISearchResult`.
    #[allow(unsafe_code)]
    if let Ok(collection) = unsafe { search_res.Updates() } {
        // SAFETY: Queries collection count.
        #[allow(unsafe_code)]
        let count = unsafe { collection.Count() }.unwrap_or(0);
        for idx in 0..count.min(50) {
            // SAFETY: Bounded index `0..count`.
            #[allow(unsafe_code)]
            if let Ok(update) = unsafe { collection.get_Item(idx) } {
                // SAFETY: Reads update metadata properties safely.
                #[allow(unsafe_code)]
                let title = unsafe { update.Title() }
                    .map_or_else(|_| "Windows Update".to_owned(), |b| b.to_string());
                // SAFETY: Reads downloaded flag.
                #[allow(unsafe_code)]
                let downloaded = unsafe { update.IsDownloaded() }
                    .is_ok_and(windows::Win32::Foundation::VARIANT_BOOL::as_bool);
                // SAFETY: Reads severity.
                #[allow(unsafe_code)]
                let severity = unsafe { update.MsrcSeverity() }
                    .ok()
                    .map(|b| b.to_string())
                    .filter(|s| !s.is_empty());
                // SAFETY: Reads identity for UpdateID.
                #[allow(unsafe_code)]
                let id = unsafe { update.Identity() }
                    .and_then(|ident| unsafe { ident.UpdateID() })
                    .map_or_else(|_| format!("wua-{idx}"), |b| b.to_string());
                updates.push(WindowsUpdateItem {
                    id,
                    title,
                    kb: None,
                    size_bytes: None,
                    downloaded,
                    reboot_required: false,
                    severity,
                });
            }
        }
    }

    WindowsUpdateReport {
        source: "Windows Update Agent (COM)".to_owned(),
        reboot_pending,
        updates,
        error: None,
    }
}

fn bytes_to_wide_string(bytes: &[u8]) -> String {
    let (chunks, _) = bytes.as_chunks::<2>();
    let units: Vec<u16> = chunks.iter().map(|&c| u16::from_le_bytes(c)).collect();
    from_wide_nul(&units)
}

fn query_dev_reg_prop(
    dev_info: HDEVINFO,
    dev_data: &SP_DEVINFO_DATA,
    prop: windows::Win32::Devices::DeviceAndDriverInstallation::SETUP_DI_REGISTRY_PROPERTY,
) -> Option<String> {
    let mut buf = vec![0_u8; 512];
    let mut needed = 0_u32;
    // SAFETY: `dev_info` and `dev_data` are valid; `buf` receives UTF-16 registry property.
    #[allow(unsafe_code)]
    let ok = unsafe {
        SetupDiGetDeviceRegistryPropertyW(
            dev_info,
            dev_data,
            prop,
            None,
            Some(&mut buf),
            Some(&raw mut needed),
        )
    };
    if ok.is_err() {
        return None;
    }
    let text = bytes_to_wide_string(&buf);
    (!text.is_empty()).then_some(text)
}

fn enum_subkeys(root: HKEY, path: &str) -> Vec<String> {
    let wide = wide_null(path);
    let mut hkey = HKEY::default();
    // SAFETY: Opens read-only registry key.
    #[allow(unsafe_code)]
    let open = unsafe {
        RegOpenKeyExW(
            root,
            PCWSTR(wide.as_ptr()),
            Some(0),
            KEY_READ,
            &raw mut hkey,
        )
    };
    if open.is_err() {
        return Vec::new();
    }
    let _guard = OwnedRegKey(hkey);

    let mut keys = Vec::new();
    let mut index = 0_u32;
    let mut name_buf = [0_u16; 260];
    loop {
        let mut len = u32::try_from(name_buf.len()).unwrap_or(260);
        // SAFETY: Enumerates subkeys of `hkey`.
        #[allow(unsafe_code)]
        let res = unsafe {
            RegEnumKeyExW(
                hkey,
                index,
                Some(PWSTR(name_buf.as_mut_ptr())),
                &raw mut len,
                None,
                None,
                None,
                None,
            )
        };
        if res.is_err() {
            break;
        }
        keys.push(String::from_utf16_lossy(&name_buf[..len as usize]));
        index += 1;
    }
    keys
}

fn enum_string_values(root: HKEY, path: &str) -> Vec<(String, String)> {
    let wide = wide_null(path);
    let mut hkey = HKEY::default();
    // SAFETY: Opens read-only registry key.
    #[allow(unsafe_code)]
    let open = unsafe {
        RegOpenKeyExW(
            root,
            PCWSTR(wide.as_ptr()),
            Some(0),
            KEY_READ,
            &raw mut hkey,
        )
    };
    if open.is_err() {
        return Vec::new();
    }
    let _guard = OwnedRegKey(hkey);

    let mut out = Vec::new();
    let mut index = 0_u32;
    let mut name_buf = [0_u16; 260];
    let mut data_buf = vec![0_u8; 2048];
    loop {
        let mut name_len = u32::try_from(name_buf.len()).unwrap_or(260);
        let mut data_len = u32::try_from(data_buf.len()).unwrap_or(2048);
        let mut kind = 0_u32;
        // SAFETY: Enumerates values of `hkey`.
        #[allow(unsafe_code)]
        let res = unsafe {
            RegEnumValueW(
                hkey,
                index,
                Some(PWSTR(name_buf.as_mut_ptr())),
                &raw mut name_len,
                None,
                Some(&raw mut kind),
                Some(data_buf.as_mut_ptr()),
                Some(&raw mut data_len),
            )
        };
        if res.is_err() {
            break;
        }
        index += 1;
        if kind == REG_SZ.0 {
            let name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            let val = bytes_to_wide_string(&data_buf[..data_len as usize]);
            if !name.is_empty() {
                out.push((name, val));
            }
        }
    }
    out
}

fn enum_values_binary(root: HKEY, path: &str) -> std::collections::HashMap<String, Vec<u8>> {
    let wide = wide_null(path);
    let mut hkey = HKEY::default();
    // SAFETY: Opens read-only registry key.
    #[allow(unsafe_code)]
    let open = unsafe {
        RegOpenKeyExW(
            root,
            PCWSTR(wide.as_ptr()),
            Some(0),
            KEY_READ,
            &raw mut hkey,
        )
    };
    if open.is_err() {
        return std::collections::HashMap::new();
    }
    let _guard = OwnedRegKey(hkey);

    let mut out = std::collections::HashMap::new();
    let mut index = 0_u32;
    let mut name_buf = [0_u16; 260];
    let mut data_buf = [0_u8; 64];
    loop {
        let mut name_len = u32::try_from(name_buf.len()).unwrap_or(260);
        let mut data_len = u32::try_from(data_buf.len()).unwrap_or(64);
        let mut kind = 0_u32;
        // SAFETY: Enumerates binary values of `hkey`.
        #[allow(unsafe_code)]
        let res = unsafe {
            RegEnumValueW(
                hkey,
                index,
                Some(PWSTR(name_buf.as_mut_ptr())),
                &raw mut name_len,
                None,
                Some(&raw mut kind),
                Some(data_buf.as_mut_ptr()),
                Some(&raw mut data_len),
            )
        };
        if res.is_err() {
            break;
        }
        index += 1;
        if kind == REG_BINARY.0 {
            let name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            out.insert(name, data_buf[..data_len as usize].to_vec());
        }
    }
    out
}

fn read_reg_string(root: HKEY, path: &str, value_name: &str) -> Option<String> {
    let wide_path = wide_null(path);
    let mut hkey = HKEY::default();
    // SAFETY: Opens read-only registry key.
    #[allow(unsafe_code)]
    let open = unsafe {
        RegOpenKeyExW(
            root,
            PCWSTR(wide_path.as_ptr()),
            Some(0),
            KEY_READ,
            &raw mut hkey,
        )
    };
    if open.is_err() {
        return None;
    }
    let _guard = OwnedRegKey(hkey);

    let wide_val = wide_null(value_name);
    let mut kind = REG_VALUE_TYPE::default();
    let mut buf = vec![0_u8; 1024];
    let mut len = u32::try_from(buf.len()).unwrap_or(1024);
    // SAFETY: Reads string value from open registry key.
    #[allow(unsafe_code)]
    let query = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(wide_val.as_ptr()),
            None,
            Some(&raw mut kind),
            Some(buf.as_mut_ptr()),
            Some(&raw mut len),
        )
    };
    if query.is_err() || kind != REG_SZ {
        return None;
    }
    Some(bytes_to_wide_string(&buf[..len as usize]))
}

fn read_reg_dword(root: HKEY, path: &str, value_name: &str) -> Option<u32> {
    let wide_path = wide_null(path);
    let mut hkey = HKEY::default();
    // SAFETY: Opens read-only registry key.
    #[allow(unsafe_code)]
    let open = unsafe {
        RegOpenKeyExW(
            root,
            PCWSTR(wide_path.as_ptr()),
            Some(0),
            KEY_READ,
            &raw mut hkey,
        )
    };
    if open.is_err() {
        return None;
    }
    let _guard = OwnedRegKey(hkey);

    let wide_val = wide_null(value_name);
    let mut kind = REG_VALUE_TYPE::default();
    let mut buf = [0_u8; 4];
    let mut len = 4_u32;
    // SAFETY: Reads 4-byte DWORD value from open registry key.
    #[allow(unsafe_code)]
    let query = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(wide_val.as_ptr()),
            None,
            Some(&raw mut kind),
            Some(buf.as_mut_ptr()),
            Some(&raw mut len),
        )
    };
    if query.is_err() || kind != REG_DWORD || len != 4 {
        return None;
    }
    Some(u32::from_le_bytes(buf))
}

fn read_reg_qword(root: HKEY, path: &str, value_name: &str) -> Option<u64> {
    let wide_path = wide_null(path);
    let mut hkey = HKEY::default();
    // SAFETY: Opens read-only registry key.
    #[allow(unsafe_code)]
    let open = unsafe {
        RegOpenKeyExW(
            root,
            PCWSTR(wide_path.as_ptr()),
            Some(0),
            KEY_READ,
            &raw mut hkey,
        )
    };
    if open.is_err() {
        return None;
    }
    let _guard = OwnedRegKey(hkey);

    let wide_val = wide_null(value_name);
    let mut kind = REG_VALUE_TYPE::default();
    let mut buf = [0_u8; 8];
    let mut len = 8_u32;
    // SAFETY: Reads 8-byte QWORD value from open registry key.
    #[allow(unsafe_code)]
    let query = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(wide_val.as_ptr()),
            None,
            Some(&raw mut kind),
            Some(buf.as_mut_ptr()),
            Some(&raw mut len),
        )
    };
    if query.is_err() || kind != REG_QWORD || len != 8 {
        return None;
    }
    Some(u64::from_le_bytes(buf))
}

struct OwnedRegKey(HKEY);

impl Drop for OwnedRegKey {
    fn drop(&mut self) {
        if !self.0.0.is_null() {
            // SAFETY: Key handle is exclusively owned.
            #[allow(unsafe_code)]
            unsafe {
                let _ = RegCloseKey(self.0);
            }
        }
    }
}

struct OwnedDevInfo(HDEVINFO);

impl Drop for OwnedDevInfo {
    fn drop(&mut self) {
        if self.0.0 != 0 && self.0.0 != -1 {
            // SAFETY: Device info set was returned by `SetupDiGetClassDevsW`.
            #[allow(unsafe_code)]
            unsafe {
                let _ = SetupDiDestroyDeviceInfoList(self.0);
            }
        }
    }
}
