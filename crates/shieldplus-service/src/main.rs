#[cfg(windows)]
fn main() -> std::process::ExitCode {
    use shieldplus_service::SERVICE_NAME;
    use windows_service::service_dispatcher;

    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(result) =
        shieldplus_service::handlers::network_privacy_ops::run_elevated_cli_helper(&args)
    {
        return match result {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("ShieldPlus elevated helper failed: {err}");
                std::process::ExitCode::FAILURE
            }
        };
    }
    if args
        .iter()
        .any(|a| matches!(a.as_str(), "--local-session" | "--pipe-name" | "--data-dir"))
    {
        return run_local_console(&args);
    }

    if let Err(error) = service_dispatcher::start(SERVICE_NAME, ffi_service_main) {
        eprintln!("ShieldPlus SCM dispatcher failed: {error}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}

#[cfg(windows)]
fn run_local_console(args: &[String]) -> std::process::ExitCode {
    use shieldplus_service::{config::ServiceConfig, server::ServiceHost};
    use std::{sync::atomic::Ordering, thread, time::Duration};

    let config = ServiceConfig::from_args(args);
    let mut host = match ServiceHost::start(config) {
        Ok(h) => h,
        Err(err) => {
            eprintln!("Failed starting ShieldPlus local session host: {err}");
            return std::process::ExitCode::FAILURE;
        }
    };
    while !host.ctx.shutdown.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(250));
    }
    host.shutdown();
    std::process::ExitCode::SUCCESS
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
    use shieldplus_service::{SERVICE_NAME, config::ServiceConfig, server::ServiceHost};
    use std::{os::windows::io::AsRawHandle, sync::mpsc, time::Duration};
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

    let scm_state_dir =
        shieldplus_windows::system::query_service_state_directory(handle.as_raw_handle());

    let mut status = ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::StartPending,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 1,
        wait_hint: Duration::from_secs(5),
        process_id: None,
    };
    handle.set_service_status(status.clone())?;

    let mut host =
        match ServiceHost::start(ServiceConfig::from_args_with_state_dir(&[], scm_state_dir)) {
            Ok(h) => h,
            Err(err) => {
                eprintln!("ShieldPlus service initialization error: {err}");
                status.current_state = ServiceState::Stopped;
                status.exit_code = ServiceExitCode::Win32(1);
                let _ = handle.set_service_status(status);
                return Ok(());
            }
        };

    status.current_state = ServiceState::Running;
    status.controls_accepted = ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN;
    status.checkpoint = 0;
    status.wait_hint = Duration::ZERO;
    handle.set_service_status(status.clone())?;

    let _ = stopped.recv();
    host.shutdown();

    status.current_state = ServiceState::Stopped;
    status.controls_accepted = ServiceControlAccept::empty();
    handle.set_service_status(status)
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("ShieldPlus service requires Windows SCM.");
    std::process::ExitCode::FAILURE
}
