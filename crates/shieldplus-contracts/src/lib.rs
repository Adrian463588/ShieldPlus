use serde::Serialize;

pub mod scan;

#[cfg(test)]
mod scan_tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CapabilityState {
    Unknown,
    Unsupported,
    NotImplemented,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityStatus {
    pub state: CapabilityState,
    pub reason: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundationStatus {
    pub product_stage: &'static str,
    pub protection: CapabilityStatus,
    pub scanner: CapabilityStatus,
    pub windows_service: CapabilityStatus,
}

impl FoundationStatus {
    #[must_use]
    pub const fn sprint_zero() -> Self {
        Self {
            product_stage: "foundationOnly",
            protection: CapabilityStatus {
                state: CapabilityState::Unknown,
                reason: "No production engine or service is connected.",
            },
            scanner: CapabilityStatus {
                state: CapabilityState::NotImplemented,
                reason: "File scanning is outside the Sprint 0 foundation.",
            },
            windows_service: CapabilityStatus {
                state: CapabilityState::NotImplemented,
                reason: "The Windows service is outside the Sprint 0 foundation.",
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
