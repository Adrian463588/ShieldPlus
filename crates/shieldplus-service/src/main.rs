#[cfg(windows)]
fn main() -> windows_service::Result<()> {
    use shieldplus_service::SERVICE_NAME;
    use windows_service::service_dispatcher;

    service_dispatcher::start(SERVICE_NAME, ffi_service_main)
}

#[cfg(windows)]
windows_service::define_windows_service!(ffi_service_main, service_main);

#[cfg(windows)]
fn service_main(_: Vec<std::ffi::OsString>) {
    if let Err(error) = serve() {
        eprintln!("ShieldPlus service failed: {error}");
        std::process::exit(1);
    }
}

#[cfg(windows)]
fn serve() -> windows_service::Result<()> {
    use shieldplus_service::SERVICE_NAME;
    use std::{sync::mpsc, time::Duration};
    use windows_service::{
        service::{
            ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus,
            ServiceType,
        },
        service_control_handler::{self, ServiceControlHandlerResult},
    };

    // The control callback never blocks. Multiple stop signals coalesce in one slot.
    let (stop, stopped) = mpsc::sync_channel(1);
    let handle = service_control_handler::register(SERVICE_NAME, move |control| match control {
        ServiceControl::Stop | ServiceControl::Shutdown => {
            let _ = stop.try_send(());
            ServiceControlHandlerResult::NoError
        }
        ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
        _ => ServiceControlHandlerResult::NotImplemented,
    })?;
    let mut status = ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::ZERO,
        process_id: None,
    };
    handle.set_service_status(status.clone())?;
    let _ = stopped.recv();
    status.current_state = ServiceState::Stopped;
    status.controls_accepted = ServiceControlAccept::empty();
    handle.set_service_status(status)
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("ShieldPlus service requires Windows SCM.");
    std::process::ExitCode::FAILURE
}
