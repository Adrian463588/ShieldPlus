pub mod auth;
pub mod config;
pub mod handlers;
pub mod monitors;
pub mod server;
pub mod state;

/// Name registered with the Windows Service Control Manager.
pub const SERVICE_NAME: &str = "ShieldPlusSecurityService";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceReadiness {
    Running,
    Stopped,
    Pending,
    Paused,
    NotInstalled,
    Unknown,
}

/// Reads the service process state using the caller's existing Windows token.
///
/// A running process does not imply background scanning or protection.
#[cfg(windows)]
#[must_use]
pub fn read_status() -> ServiceReadiness {
    use windows_service::{
        Error,
        service::{ServiceAccess, ServiceState},
        service_manager::{ServiceManager, ServiceManagerAccess},
    };

    // ERROR_SERVICE_DOES_NOT_EXIST. Access-denied and other errors remain Unknown.
    const SERVICE_DOES_NOT_EXIST: i32 = 1060;
    let Ok(manager) = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
    else {
        return ServiceReadiness::Unknown;
    };
    let service = match manager.open_service(SERVICE_NAME, ServiceAccess::QUERY_STATUS) {
        Ok(service) => service,
        Err(Error::Winapi(error)) if error.raw_os_error() == Some(SERVICE_DOES_NOT_EXIST) => {
            return ServiceReadiness::NotInstalled;
        }
        Err(_) => return ServiceReadiness::Unknown,
    };
    match service.query_status().map(|status| status.current_state) {
        Ok(ServiceState::Running) => ServiceReadiness::Running,
        Ok(ServiceState::Stopped) => ServiceReadiness::Stopped,
        Ok(ServiceState::Paused) => ServiceReadiness::Paused,
        Ok(_) => ServiceReadiness::Pending,
        Err(_) => ServiceReadiness::Unknown,
    }
}

#[cfg(not(windows))]
#[must_use]
pub const fn read_status() -> ServiceReadiness {
    ServiceReadiness::Unknown
}
