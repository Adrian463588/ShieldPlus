use std::sync::Arc;

use shieldplus_contracts::{
    ipc::{ServiceOperation, ServiceReply},
    scan::{ApiError, ApiErrorCode},
};
use shieldplus_storage::StorageError;
use shieldplus_windows::pipe::CallerIdentity;

use crate::{auth::authorize_operation, state::ServiceContext};

pub mod network_privacy_ops;
pub mod protection_ops;
pub mod scan_ops;
pub mod security_ops;
pub mod utilities_ops;

/// Enforces caller authorization and dispatches one typed `ServiceOperation`.
///
/// # Errors
/// Returns `ApiError` on unauthorized identity, conflict, invalid input, or internal failure.
pub fn dispatch_operation(
    ctx: &Arc<ServiceContext>,
    caller: &CallerIdentity,
    op: ServiceOperation,
) -> Result<ServiceReply, ApiError> {
    authorize_operation(&op, caller, &ctx.config.service_user_sid, ctx.config.mode)?;

    let changes_monitoring = match &op {
        ServiceOperation::SetMonitoringEnabled { .. }
        | ServiceOperation::ConfigureCanaryDir { .. } => true,
        ServiceOperation::UpdateSettings { patch, .. } => patch.monitoring_enabled.is_some(),
        _ => false,
    };
    let _policy_update = if changes_monitoring {
        Some(ctx.monitoring_policy_gate.lock().map_err(|_| ApiError {
            code: ApiErrorCode::Internal,
            message: "Monitoring settings are unavailable.".to_owned(),
        })?)
    } else {
        None
    };

    match op {
        ServiceOperation::GetRuntimeStatus
        | ServiceOperation::GetLastScan
        | ServiceOperation::GetActiveScan
        | ServiceOperation::GetActiveScans
        | ServiceOperation::ListScanDrives
        | ServiceOperation::GetScanHistory { .. }
        | ServiceOperation::GetScanReport { .. }
        | ServiceOperation::ExportScanReport { .. }
        | ServiceOperation::StartScan { .. }
        | ServiceOperation::PauseScan { .. }
        | ServiceOperation::ResumeScan { .. }
        | ServiceOperation::CancelScan { .. }
        | ServiceOperation::ListQuarantine
        | ServiceOperation::QuarantineFile { .. }
        | ServiceOperation::RestoreQuarantine { .. }
        | ServiceOperation::DeleteQuarantine { .. }
        | ServiceOperation::ListExclusions
        | ServiceOperation::AddExclusion { .. }
        | ServiceOperation::RemoveExclusion { .. }
        | ServiceOperation::GetUpdateStatus
        | ServiceOperation::CheckUpdates
        | ServiceOperation::RunAllUpdates
        | ServiceOperation::RunFreshClamUpdate
        | ServiceOperation::InstallAppUpdate { .. }
        | ServiceOperation::ImportOfflineBundle { .. }
        | ServiceOperation::RollbackEngineGeneration { .. }
        | ServiceOperation::GetDiagnostics => scan_ops::handle(ctx, caller, op),

        ServiceOperation::GetProtectionOverview
        | ServiceOperation::SetMonitoringEnabled { .. }
        | ServiceOperation::TriggerMonitoringReconcile
        | ServiceOperation::SetUsbPolicy { .. }
        | ServiceOperation::ScanRemovableDevice { .. }
        | ServiceOperation::SaveSchedule { .. }
        | ServiceOperation::DeleteSchedule { .. }
        | ServiceOperation::SetResourceProfile { .. }
        | ServiceOperation::SetBehavioralMonitoring { .. }
        | ServiceOperation::DismissBehavioralAlert { .. }
        | ServiceOperation::RemediateBehavioralAlert { .. } => protection_ops::handle(ctx, op),

        ServiceOperation::GetNetworkOverview
        | ServiceOperation::ApplyFirewallRule { .. }
        | ServiceOperation::DeleteFirewallRule { .. }
        | ServiceOperation::RollbackFirewallRules
        | ServiceOperation::EnableFirewallProfile { .. }
        | ServiceOperation::SetDnsProtection { .. }
        | ServiceOperation::AddDnsRule { .. }
        | ServiceOperation::RemoveDnsRule { .. }
        | ServiceOperation::GetPrivacyOverview
        | ServiceOperation::SetParentalPolicy { .. } => network_privacy_ops::handle(ctx, op),

        ServiceOperation::GetAdvancedSecurityOverview
        | ServiceOperation::ApproveIntegrityBaseline { .. }
        | ServiceOperation::RemoveIntegrityBaseline { .. }
        | ServiceOperation::CheckIntegrityBaselines
        | ServiceOperation::ConfigureCanaryDir { .. }
        | ServiceOperation::InspectFileStatic { .. } => security_ops::handle(ctx, op),

        ServiceOperation::PreviewCleanup
        | ServiceOperation::PreviewCleanupWithOptions { .. }
        | ServiceOperation::ExecuteCleanup { .. }
        | ServiceOperation::EmptyRecycleBin { .. }
        | ServiceOperation::AnalyzeStorage { .. }
        | ServiceOperation::ListStartupItems
        | ServiceOperation::SetStartupItemEnabled { .. }
        | ServiceOperation::PreviewShred { .. }
        | ServiceOperation::ExecuteShred { .. }
        | ServiceOperation::CheckWindowsUpdates
        | ServiceOperation::ListDrivers
        | ServiceOperation::GetHardwareMetrics
        | ServiceOperation::ListInstalledSoftware
        | ServiceOperation::ListActivityEvents { .. }
        | ServiceOperation::ExportActivityEvents { .. }
        | ServiceOperation::ListNotifications
        | ServiceOperation::MarkNotificationRead { .. }
        | ServiceOperation::GetSettings
        | ServiceOperation::UpdateSettings { .. } => utilities_ops::handle(ctx, op),
    }
}

#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn map_storage_err(err: StorageError) -> ApiError {
    match err {
        StorageError::RevisionConflict => ApiError {
            code: ApiErrorCode::Conflict,
            message: "Policy or setting was modified concurrently; refresh and retry.".to_owned(),
        },
        StorageError::NotFound => ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Requested record was not found.".to_owned(),
        },
        StorageError::PageOutOfRange | StorageError::ReportIdTooLong => ApiError {
            code: ApiErrorCode::InvalidInput,
            message: err.to_string(),
        },
        _ => ApiError {
            code: ApiErrorCode::Internal,
            message: format!("Storage failure: {err}"),
        },
    }
}
