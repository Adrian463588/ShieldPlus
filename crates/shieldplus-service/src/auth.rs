use shieldplus_contracts::{
    ipc::ServiceOperation,
    scan::{ApiError, ApiErrorCode},
};
use shieldplus_windows::pipe::{CallerIdentity, is_current_process_admin};

use crate::config::ServiceRuntimeMode;

/// Enforces Windows caller-identity and privilege boundaries on every IPC operation.
///
/// # Errors
/// Returns `ApiErrorCode::Unauthorized` when the caller lacks required identity or admin privilege,
/// or `ApiErrorCode::InvalidInput` when destructive operations lack explicit confirmation.
pub fn authorize_operation(
    op: &ServiceOperation,
    caller: &CallerIdentity,
    service_user_sid: &str,
    mode: ServiceRuntimeMode,
) -> Result<(), ApiError> {
    if mode == ServiceRuntimeMode::LocalSession
        && !caller.is_admin
        && caller.sid != service_user_sid
    {
        return Err(ApiError {
            code: ApiErrorCode::Unauthorized,
            message: "Caller SID does not match local session user.".to_owned(),
        });
    }

    match op {
        ServiceOperation::ConfigureCanaryDir { .. }
            if (!caller.is_admin
                && (mode == ServiceRuntimeMode::ScmService || is_current_process_admin()))
                || (mode != ServiceRuntimeMode::ScmService && caller.sid != service_user_sid) =>
        {
            Err(unauthorized(
                "Canary changes require the local session owner or a Windows administrator.",
            ))
        }
        ServiceOperation::PreviewCleanup
        | ServiceOperation::PreviewCleanupWithOptions { .. }
        | ServiceOperation::ExecuteCleanup { .. }
            if mode == ServiceRuntimeMode::ScmService || caller.sid != service_user_sid =>
        {
            Err(unauthorized(
                "Temporary cleanup requires your ShieldPlus local session.",
            ))
        }
        ServiceOperation::ApplyFirewallRule { .. }
        | ServiceOperation::DeleteFirewallRule { .. }
        | ServiceOperation::RollbackFirewallRules
        | ServiceOperation::EnableFirewallProfile { .. }
            if !caller.is_admin =>
        {
            Err(unauthorized(
                "Administrator privileges are required to modify Windows Firewall rules.",
            ))
        }
        ServiceOperation::SetDnsProtection {
            apply_hosts_sinkhole: true,
            ..
        } if !caller.is_admin => Err(unauthorized(
            "Administrator privileges are required to update the system hosts sinkhole.",
        )),
        ServiceOperation::SetStartupItemEnabled { id, .. }
            if id.starts_with("hklm:") && !caller.is_admin =>
        {
            Err(unauthorized(
                "Administrator privileges are required to modify machine-wide startup entries.",
            ))
        }
        ServiceOperation::AddExclusion { value, .. }
            if is_system_wide_path(value) && !caller.is_admin =>
        {
            Err(unauthorized(
                "Administrator privileges are required to exclude system directories.",
            ))
        }
        ServiceOperation::DeleteQuarantine {
            confirmed: false, ..
        }
        | ServiceOperation::ExecuteShred {
            confirmed: false, ..
        }
        | ServiceOperation::EmptyRecycleBin {
            confirmed: false, ..
        }
        | ServiceOperation::InstallAppUpdate {
            confirmed: false, ..
        } => Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Explicit user confirmation is required for this sensitive operation."
                .to_owned(),
        }),
        _ => Ok(()),
    }
}

fn is_system_wide_path(raw: &str) -> bool {
    let lower = raw.trim().to_ascii_lowercase();
    lower.starts_with(r"c:\windows")
        || lower.starts_with(r"c:\program files")
        || lower.starts_with(r"c:\programdata")
}

fn unauthorized(msg: &str) -> ApiError {
    ApiError {
        code: ApiErrorCode::Unauthorized,
        message: msg.to_owned(),
    }
}
