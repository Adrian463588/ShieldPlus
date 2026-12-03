use std::{
    borrow::Cow,
    env,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use shieldplus_contracts::{
    CapabilityState, CapabilityStatus,
    ipc::{
        IPC_PROTOCOL_VERSION, PipeRequest, ServiceOperation, ServiceReply, decode_pipe_response,
    },
    protection::{ResourceProfile, ServiceConnectionState},
    scan::{ApiError, ApiErrorCode, EngineStatus, EngineStatusState, RuntimeStatus},
};
use shieldplus_windows::pipe::{connect_pipe, current_process_user_sid};
use uuid::Uuid;
use windows_service::{
    Error as WinSvcError,
    service::{ServiceAccess, ServiceState},
    service_manager::{ServiceManager, ServiceManagerAccess},
};

pub const SERVICE_NAME: &str = "ShieldPlusSecurityService";
pub const SCM_PIPE_NAME: &str = r"\\.\pipe\ShieldPlusService";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScmStatus {
    Running,
    Stopped,
    Paused,
    Pending,
    NotInstalled,
    Unknown,
}

/// Reads the Windows SCM state for `ShieldPlusSecurityService` using existing token access.
#[must_use]
pub fn read_scm_status() -> ScmStatus {
    const SERVICE_DOES_NOT_EXIST: i32 = 1060;
    let Ok(manager) = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
    else {
        return ScmStatus::Unknown;
    };
    let service = match manager.open_service(SERVICE_NAME, ServiceAccess::QUERY_STATUS) {
        Ok(svc) => svc,
        Err(WinSvcError::Winapi(err)) if err.raw_os_error() == Some(SERVICE_DOES_NOT_EXIST) => {
            return ScmStatus::NotInstalled;
        }
        Err(_) => return ScmStatus::Unknown,
    };
    match service.query_status().map(|s| s.current_state) {
        Ok(ServiceState::Running) => ScmStatus::Running,
        Ok(ServiceState::Stopped) => ScmStatus::Stopped,
        Ok(ServiceState::Paused) => ScmStatus::Paused,
        Ok(_) => ScmStatus::Pending,
        Err(_) => ScmStatus::Unknown,
    }
}

#[must_use]
pub fn user_session_pipe_name() -> String {
    let sanitize = |raw: &str| -> String {
        raw.chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect()
    };
    let sid = current_process_user_sid().unwrap_or_else(|_| "unknown".to_owned());
    let sanitized_sid = sanitize(&sid);
    let sanitized_ver = sanitize(env!("CARGO_PKG_VERSION"));
    format!(r"\\.\pipe\ShieldPlusUser-{sanitized_sid}-v{sanitized_ver}")
}

/// Sends an IPC operation over the active SCM or per-user local-session pipe.
///
/// # Errors
/// Returns `ApiErrorCode::EngineUnavailable` if neither service pipe is accepting connections.
pub fn call_service(op: &ServiceOperation, timeout: Duration) -> Result<ServiceReply, ApiError> {
    let user_pipe = user_session_pipe_name();
    let candidates: Vec<&str> = if read_scm_status() == ScmStatus::Running {
        vec![user_pipe.as_str(), SCM_PIPE_NAME]
    } else {
        vec![user_pipe.as_str()]
    };

    let mut last_err = None;
    for pipe_name in candidates {
        match send_on_pipe(pipe_name, timeout, op) {
            Ok(reply) => return Ok(reply),
            Err(err) if err.code == ApiErrorCode::EngineUnavailable => {
                last_err = Some(err);
            }
            Err(err) => return Err(err),
        }
    }

    Err(last_err.unwrap_or_else(|| ApiError {
        code: ApiErrorCode::EngineUnavailable,
        message: "ShieldPlus protection service is not connected.".to_owned(),
    }))
}

fn send_on_pipe(
    pipe_name: &str,
    timeout: Duration,
    operation: &ServiceOperation,
) -> Result<ServiceReply, ApiError> {
    let mut stream = connect_pipe(pipe_name, timeout).map_err(|err| ApiError {
        code: ApiErrorCode::EngineUnavailable,
        message: format!("Protection service unavailable: {err}"),
    })?;
    let request = PipeRequest {
        protocol_version: IPC_PROTOCOL_VERSION,
        request_id: Uuid::new_v4().to_string(),
        operation: operation.clone(),
    };
    let encoded = serde_json::to_vec(&request).map_err(|err| ApiError {
        code: ApiErrorCode::Internal,
        message: format!("IPC request serialization failed: {err}"),
    })?;
    stream.write_frame(&encoded).map_err(|err| ApiError {
        code: ApiErrorCode::Internal,
        message: format!("IPC write failed: {err}"),
    })?;
    let raw = stream.read_frame().map_err(|err| ApiError {
        code: ApiErrorCode::Internal,
        message: format!("IPC read failed: {err}"),
    })?;
    let resp = decode_pipe_response(&raw)?;
    resp.result
}

/// Returns an honest disconnected `RuntimeStatus` reflecting real SCM readiness when pipes are down.
#[must_use]
pub fn disconnected_runtime_status() -> RuntimeStatus {
    let scm = read_scm_status();
    let (svc_state, conn_state, reason) = match scm {
        ScmStatus::Running => (
            EngineStatusState::Error,
            ServiceConnectionState::Disconnected,
            "SCM service is running but named pipe is unavailable.",
        ),
        ScmStatus::Stopped => (
            EngineStatusState::Unavailable,
            ServiceConnectionState::Stopped,
            "ShieldPlus Windows service is installed but stopped.",
        ),
        ScmStatus::Paused => (
            EngineStatusState::Unavailable,
            ServiceConnectionState::Paused,
            "ShieldPlus Windows service is paused.",
        ),
        ScmStatus::Pending => (
            EngineStatusState::Unavailable,
            ServiceConnectionState::Pending,
            "ShieldPlus Windows service is transitioning state.",
        ),
        ScmStatus::NotInstalled => (
            EngineStatusState::Unavailable,
            ServiceConnectionState::NotInstalled,
            "Windows service not installed; start local session service to enable scans.",
        ),
        ScmStatus::Unknown => (
            EngineStatusState::Unavailable,
            ServiceConnectionState::Unknown,
            "Unable to query Windows service state; start local session service.",
        ),
    };

    RuntimeStatus {
        protection: CapabilityStatus {
            state: CapabilityState::Unknown,
            reason: Cow::Borrowed("Protection service not connected."),
        },
        clamav: EngineStatus {
            state: EngineStatusState::Unavailable,
            version: None,
            signature_version: None,
            built_at_unix_seconds: None,
            reason: "Connect to protection service to query ClamAV.".to_owned(),
        },
        yara_x: EngineStatus {
            state: EngineStatusState::Unavailable,
            version: None,
            signature_version: None,
            built_at_unix_seconds: None,
            reason: "Connect to protection service to query YARA-X.".to_owned(),
        },
        windows_service: EngineStatus {
            state: svc_state,
            version: None,
            signature_version: None,
            built_at_unix_seconds: None,
            reason: reason.to_owned(),
        },
        service_connection: conn_state,
        monitoring_active: false,
        usb_protection_ready: false,
        firewall_active: None,
        resource_profile: ResourceProfile::Balanced,
        service_version: None,
        service_elevated: false,
    }
}

/// Spawns `shieldplus-service.exe --local-session` detached and waits for its version-matched named pipe.
///
/// # Errors
/// Returns `ApiError` if the sidecar executable cannot be located or fails to bind its pipe.
pub fn start_local_session_service() -> Result<u32, ApiError> {
    if let Ok(ServiceReply::RuntimeStatus(status)) = call_service(
        &ServiceOperation::GetRuntimeStatus,
        Duration::from_millis(200),
    ) && status.service_version.as_deref() == Some(env!("CARGO_PKG_VERSION"))
    {
        return Ok(0);
    }

    let Some(exe) = find_service_executable() else {
        return Err(ApiError {
            code: ApiErrorCode::EngineUnavailable,
            message: "shieldplus-service.exe sidecar could not be located.".to_owned(),
        });
    };

    let child = Command::new(&exe)
        .arg("--local-session")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|err| ApiError {
            code: ApiErrorCode::Internal,
            message: format!("Failed starting local protection service: {err}"),
        })?;
    let pid = child.id();

    let user_pipe = user_session_pipe_name();
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if send_on_pipe(
            &user_pipe,
            Duration::from_millis(200),
            &ServiceOperation::GetRuntimeStatus,
        )
        .is_ok()
        {
            return Ok(pid);
        }
        thread::sleep(Duration::from_millis(100));
    }

    Err(ApiError {
        code: ApiErrorCode::Timeout,
        message: "Local protection service started but its IPC pipe did not respond in time."
            .to_owned(),
    })
}

#[must_use]
pub fn find_service_executable() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("shieldplus-service.exe"));
        candidates.push(dir.join("shieldplus-service-x86_64-pc-windows-msvc.exe"));
        candidates.push(dir.join("bin").join("shieldplus-service.exe"));
    }
    #[cfg(debug_assertions)]
    if let Some(manifest) = option_env!("CARGO_MANIFEST_DIR") {
        let root = PathBuf::from(manifest).join("..").join("..").join("..");
        candidates.push(
            root.join("target")
                .join("debug")
                .join("shieldplus-service.exe"),
        );
        candidates.push(
            root.join("target")
                .join("release")
                .join("shieldplus-service.exe"),
        );
    }
    candidates.push(PathBuf::from(
        r"C:\Program Files\ShieldPlus\shieldplus-service.exe",
    ));
    candidates.into_iter().find(|p| p.is_file())
}
