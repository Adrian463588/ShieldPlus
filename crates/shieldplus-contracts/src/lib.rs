use std::borrow::Cow;

use serde::{Deserialize, Serialize};

pub mod ai;
pub mod ipc;
pub mod network;
pub mod privacy;
pub mod protection;
pub mod scan;
pub mod security_intel;
pub mod utilities;

#[cfg(test)]
mod ipc_tests;
#[cfg(test)]
mod scan_tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CapabilityState {
    Healthy,
    Degraded,
    Disabled,
    Unknown,
    Unsupported,
    NotImplemented,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityStatus {
    pub state: CapabilityState,
    pub reason: Cow<'static, str>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundationStatus {
    pub product_stage: Cow<'static, str>,
    pub protection: CapabilityStatus,
    pub scanner: CapabilityStatus,
    pub windows_service: CapabilityStatus,
}

impl FoundationStatus {
    #[must_use]
    pub const fn sprint_zero() -> Self {
        Self {
            product_stage: Cow::Borrowed("foundationOnly"),
            protection: CapabilityStatus {
                state: CapabilityState::Unknown,
                reason: Cow::Borrowed("No production engine or service is connected."),
            },
            scanner: CapabilityStatus {
                state: CapabilityState::NotImplemented,
                reason: Cow::Borrowed("File scanning is outside the Sprint 0 foundation."),
            },
            windows_service: CapabilityStatus {
                state: CapabilityState::NotImplemented,
                reason: Cow::Borrowed("The Windows service is outside the Sprint 0 foundation."),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CapabilityState, FoundationStatus};

    #[test]
    fn foundation_never_reports_protection_as_healthy() {
        let status = FoundationStatus::sprint_zero();

        assert_eq!(status.protection.state, CapabilityState::Unknown);
        assert_eq!(status.scanner.state, CapabilityState::NotImplemented);
        assert_eq!(
            status.windows_service.state,
            CapabilityState::NotImplemented
        );
    }
}
