#![cfg(windows)]

use std::{
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

use shieldplus_service::{SERVICE_NAME, ServiceReadiness, read_status};
use windows_service::{
    service::{
        Service, ServiceAccess, ServiceAction, ServiceActionType, ServiceErrorControl,
        ServiceFailureActions, ServiceFailureResetPeriod, ServiceInfo, ServiceSidType,
        ServiceStartType, ServiceType,
    },
    service_manager::{ServiceManager, ServiceManagerAccess},
};

const SERVICE_EXE: &str = "shieldplus-service.exe";

struct TestDirectory(PathBuf);

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.0.join(SERVICE_EXE));
        let _ = fs::remove_dir(&self.0);
    }
}

struct TestService(Service);

impl Drop for TestService {
    fn drop(&mut self) {
        let _ = self.0.stop();
        let deadline = Instant::now() + Duration::from_secs(15);
        while read_status() == ServiceReadiness::Pending && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(100));
        }
        let _ = self.0.delete();
    }
}

fn wait_for<T>(description: &str, mut sample: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if let Some(value) = sample() {
            return value;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {description}"
        );
        thread::sleep(Duration::from_millis(100));
    }
}

fn spawn_pid(service: &Service) -> Option<u32> {
    if read_status() != ServiceReadiness::Running {
        return None;
    }
    service.query_status().ok()?.process_id
}

fn end_process(taskkill: &Path, pid: u32) {
    assert_ne!(pid, 0);
    let code = Command::new(taskkill)
        .args(["/F", "/PID", &pid.to_string()])
        .status()
        .expect("run the Windows process termination utility");
    assert!(code.success(), "test service process was not terminated");
}

fn register_service(executable: PathBuf) -> TestService {
    let manager = ServiceManager::local_computer(
        None::<&str>,
        ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE,
    )
    .expect("open local SCM");
    let info = ServiceInfo {
        name: OsString::from(SERVICE_NAME),
        display_name: OsString::from("ShieldPlus Security Service (CI)"),
        service_type: ServiceType::OWN_PROCESS,
        start_type: ServiceStartType::AutoStart,
        error_control: ServiceErrorControl::Normal,
        executable_path: executable,
        launch_arguments: vec![],
        dependencies: vec![],
        account_name: Some(OsString::from(r"NT AUTHORITY\LocalService")),
        account_password: None,
    };
    let access = ServiceAccess::START
        | ServiceAccess::STOP
        | ServiceAccess::DELETE
        | ServiceAccess::QUERY_STATUS
        | ServiceAccess::QUERY_CONFIG
        | ServiceAccess::CHANGE_CONFIG;
    let service = TestService(
        manager
            .create_service(&info, access)
            .expect("register service"),
    );
    let svc = &service.0;
    svc.set_config_service_sid_info(ServiceSidType::Restricted)
        .expect("restrict the service SID");
    let actions = ServiceFailureActions {
        reset_period: ServiceFailureResetPeriod::After(Duration::from_hours(1)),
        reboot_msg: None,
        command: None,
        actions: Some(vec![
            ServiceAction {
                action_type: ServiceActionType::Restart,
                delay: Duration::from_secs(1),
            },
            ServiceAction {
                action_type: ServiceActionType::None,
                delay: Duration::ZERO,
            },
        ]),
    };
    svc.update_failure_actions(actions)
        .expect("set one retry per failure window");
    service
}

#[test]
#[ignore = "registers and forcibly stops a test service on a disposable GitHub-hosted Windows runner"]
fn scm_runs_and_recovers_the_restricted_service_without_desktop() {
    assert_eq!(env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
    assert_eq!(
        env::var("RUNNER_ENVIRONMENT").as_deref(),
        Ok("github-hosted")
    );
    assert_eq!(read_status(), ServiceReadiness::NotInstalled);

    let program_files = PathBuf::from(env::var_os("ProgramFiles").expect("Program Files"));
    let taskkill = PathBuf::from(env::var_os("SystemRoot").expect("Windows directory"))
        .join("System32/taskkill.exe");
    let staging = program_files.join("ShieldPlus Service CI");
    fs::create_dir(&staging).expect("create a fresh protected service directory");
    let staging = TestDirectory(staging);
    let executable = staging.0.join(SERVICE_EXE);
    fs::copy(env!("CARGO_BIN_EXE_shieldplus-service"), &executable).expect("stage the service");
    let service = register_service(executable);
    let svc = &service.0;
    let config = svc.query_config().expect("read back service configuration");
    assert_eq!(config.start_type, ServiceStartType::AutoStart);
    let account = config.account_name.expect("configured service account");
    assert!(
        account
            .to_string_lossy()
            .eq_ignore_ascii_case(r"NT AUTHORITY\LocalService")
    );
    assert_eq!(read_status(), ServiceReadiness::Stopped);

    svc.start::<&str>(&[]).expect("start service");
    let first = wait_for("running service", || spawn_pid(svc));
    assert!(svc.stop().is_ok(), "send graceful stop");
    wait_for("stopped service", || {
        (read_status() == ServiceReadiness::Stopped).then_some(())
    });
    println!("SCM start, read-only status and graceful stop passed");

    svc.start::<&str>(&[]).expect("restart service");
    let second = wait_for("restarted service", || spawn_pid(svc));
    assert_ne!(second, first);
    end_process(&taskkill, second);
    let recovered = wait_for("crash recovery", || {
        spawn_pid(svc).filter(|pid| *pid != second)
    });
    println!("SCM restarted the service after a forced termination");

    end_process(&taskkill, recovered);
    wait_for("retry exhaustion", || {
        (read_status() == ServiceReadiness::Stopped).then_some(())
    });
    thread::sleep(Duration::from_secs(3));
    assert_eq!(read_status(), ServiceReadiness::Stopped);
    let recovery = svc
        .get_failure_actions()
        .expect("read back recovery policy");
    let types: Vec<_> = recovery
        .actions
        .expect("recovery action list")
        .iter()
        .map(|a| a.action_type)
        .collect();
    assert_eq!(types, [ServiceActionType::Restart, ServiceActionType::None]);

    svc.delete().expect("remove owned service");
    drop(service);
    wait_for("service removal", || {
        (read_status() == ServiceReadiness::NotInstalled).then_some(())
    });
    fs::remove_file(staging.0.join(SERVICE_EXE)).expect("remove staged service executable");
    fs::remove_dir(&staging.0).expect("remove service staging directory");
    println!("Retry limit reached and test service removed");
}
