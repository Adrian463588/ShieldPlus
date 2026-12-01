use std::{ffi::c_void, path::PathBuf};

use shieldplus_contracts::{
    privacy::{
        MediaDeviceKind, MediaPrivacyEntry, MitigationCheck, MitigationState, PrivacyAuditReport,
    },
    utilities::{DriverInventoryItem, StartupItem, WindowsUpdateItem, WindowsUpdateReport},
};
use windows::{
    Win32::{
        Devices::DeviceAndDriverInstallation::{
            DIGCF_ALLCLASSES, DIGCF_PRESENT, HDEVINFO, SP_DEVINFO_DATA, SPDRP_DEVICEDESC,
            SPDRP_DRIVER, SPDRP_MFG, SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo,
            SetupDiGetClassDevsW, SetupDiGetDeviceRegistryPropertyW,
        },
        Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_NO_MORE_ITEMS, RPC_E_CHANGED_MODE},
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
            Threading::{
                GetCurrentProcess, GetProcessMitigationPolicy, ProcessASLRPolicy,
                ProcessControlFlowGuardPolicy, ProcessDEPPolicy,
            },
            UpdateAgent::{IUpdateSession, UpdateSession},
        },
        UI::Shell::{
            QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
            SHQueryUserNotificationState,
        },
    },
    core::{BSTR, PCWSTR, PWSTR},
};

use crate::{from_wide_nul, wide_null};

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

    let mut apps: Vec<_> = read_installed_software(usize::MAX, false)
        .into_iter()
        .map(|app| {
            (
                app.name,
                app.version.unwrap_or_else(|| "Unknown".to_owned()),
            )
        })
        .collect();
    apps.sort();
    apps.dedup();
    (format!("{product_name} {display_version}"), build, apps)
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledSoftware {
    pub name: String,
    pub version: Option<String>,
    pub publisher: Option<String>,
}

/// Reads uninstall metadata. Unlisted packages and update applicability are outside this inventory.
#[must_use]
pub fn installed_software_inventory(limit: usize) -> Vec<InstalledSoftware> {
    read_installed_software(limit, true)
}

fn read_installed_software(limit: usize, include_publisher: bool) -> Vec<InstalledSoftware> {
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
        for sub in enum_subkeys(hive, path).into_iter().take(limit) {
            let full = format!(r"{path}\{sub}");
            if let Some(name) = read_reg_string(hive, &full, "DisplayName") {
                apps.push(InstalledSoftware {
                    name,
                    version: read_reg_string(hive, &full, "DisplayVersion"),
                    publisher: include_publisher
                        .then(|| read_reg_string(hive, &full, "Publisher"))
                        .flatten(),
                });
            }
        }
    }
    apps.sort();
    apps.dedup();
    apps.truncate(limit);
    apps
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
        items.push(StartupItem {
            id: format!("hkcu-run:{name}"),
            name,
            command,
            publisher: None,
            location: "Registry (Current User Run)".to_owned(),
            enabled,
            reversible: true,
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
                    items.push(StartupItem {
                        id: format!("startup-folder:{name}"),
                        name,
                        command: path.to_string_lossy().into_owned(),
                        publisher: None,
                        location: "User Startup Folder".to_owned(),
                        enabled: true,
                        reversible: false,
                    });
                }
            }
        }
    }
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
