use std::{env, fs, path::PathBuf};

use shieldplus_windows::pipe::current_process_user_sid;

/// Active service execution mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceRuntimeMode {
    ScmService,
    LocalSession,
    IsolatedTest,
}

impl ServiceRuntimeMode {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ScmService => "scmService",
            Self::LocalSession => "localSession",
            Self::IsolatedTest => "isolatedTest",
        }
    }
}

/// Resolved pipe, data directory, and bundled resource locations for `shieldplus-service`.
#[derive(Debug, Clone)]
pub struct ServiceConfig {
    pub mode: ServiceRuntimeMode,
    pub pipe_name: String,
    pub data_dir: PathBuf,
    pub resource_dir: Option<PathBuf>,
    pub extension_dir: Option<PathBuf>,
    pub service_user_sid: String,
    pub local_app_data: Option<PathBuf>,
}

impl ServiceConfig {
    /// Builds configuration for SCM (`\\.\pipe\ShieldPlusService`), `--local-session`,
    /// or `--pipe-name`/`--data-dir` overrides.
    #[must_use]
    pub fn from_args(args: &[String]) -> Self {
        Self::from_args_with_state_dir(args, None)
    }

    /// Builds configuration with an optional SCM-provisioned persistent service directory fallback.
    #[must_use]
    pub fn from_args_with_state_dir(args: &[String], scm_state_dir: Option<PathBuf>) -> Self {
        let mut local_session = false;
        let mut custom_pipe: Option<String> = None;
        let mut custom_data_dir: Option<PathBuf> = None;

        let mut iter = args.iter();
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--local-session" => local_session = true,
                "--pipe-name" => {
                    if let Some(val) = iter.next() {
                        custom_pipe = Some(val.clone());
                    }
                }
                "--data-dir" => {
                    if let Some(val) = iter.next() {
                        custom_data_dir = Some(PathBuf::from(val));
                    }
                }
                _ => {}
            }
        }

        let user_sid = current_process_user_sid().unwrap_or_else(|_| "unknown".to_owned());
        let mode = if custom_pipe.is_some() || custom_data_dir.is_some() {
            ServiceRuntimeMode::IsolatedTest
        } else if local_session {
            ServiceRuntimeMode::LocalSession
        } else {
            ServiceRuntimeMode::ScmService
        };

        let pipe_name = custom_pipe.unwrap_or_else(|| {
            if local_session {
                user_session_pipe_name(&user_sid)
            } else {
                r"\\.\pipe\ShieldPlusService".to_owned()
            }
        });

        let data_dir = custom_data_dir
            .unwrap_or_else(|| resolve_writable_data_dir(local_session, scm_state_dir));
        let resource_dir = discover_resource_dir();
        let extension_dir = discover_extension_dir();
        let local_app_data = (mode == ServiceRuntimeMode::LocalSession)
            .then(|| env::var_os("LOCALAPPDATA").map(PathBuf::from))
            .flatten();

        Self {
            mode,
            pipe_name,
            data_dir,
            resource_dir,
            extension_dir,
            service_user_sid: user_sid,
            local_app_data,
        }
    }
}

/// Derives the version-scoped per-user local session pipe name bound to a sanitized Windows SID.
/// Scoping by crate version prevents upgraded desktop binaries from accidentally attaching to a stale
/// older `shieldplus-service.exe` left running from a previous release.
#[must_use]
pub fn user_session_pipe_name(sid: &str) -> String {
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
    let sanitized_sid = sanitize(sid);
    let sanitized_ver = sanitize(env!("CARGO_PKG_VERSION"));
    format!(r"\\.\pipe\ShieldPlusUser-{sanitized_sid}-v{sanitized_ver}")
}

fn resolve_writable_data_dir(local_session: bool, scm_state_dir: Option<PathBuf>) -> PathBuf {
    if local_session {
        if let Some(local_app_data) = env::var_os("LOCALAPPDATA") {
            let candidate = PathBuf::from(local_app_data).join("ShieldPlus");
            if ensure_writable_dir(&candidate) {
                return candidate;
            }
        }
        return env::temp_dir().join("ShieldPlusUser");
    }

    let program_data = PathBuf::from(r"C:\ProgramData\ShieldPlus");
    if ensure_writable_dir(&program_data) {
        return program_data;
    }
    if let Some(state_dir) = scm_state_dir
        && ensure_writable_dir(&state_dir)
    {
        return state_dir;
    }
    env::temp_dir().join("ShieldPlusService")
}

fn ensure_writable_dir(dir: &PathBuf) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".shieldplus-write-probe");
    match fs::write(&probe, b"ok") {
        Ok(()) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn discover_resource_dir() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("resources"));
        candidates.push(dir.join("..").join("resources"));
    }
    candidates.push(PathBuf::from(r"C:\Program Files\ShieldPlus\resources"));
    #[cfg(debug_assertions)]
    if let Some(manifest) = option_env!("CARGO_MANIFEST_DIR") {
        candidates.push(
            PathBuf::from(manifest)
                .join("..")
                .join("..")
                .join("resources"),
        );
    }
    candidates
        .into_iter()
        .find(|p| p.join("rules").join("manifest.json").is_file())
}

fn discover_extension_dir() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("extensions").join("shieldplus-browser"));
        candidates.push(
            dir.join("resources")
                .join("extensions")
                .join("shieldplus-browser"),
        );
    }
    candidates.push(PathBuf::from(
        r"C:\Program Files\ShieldPlus\extensions\shieldplus-browser",
    ));
    #[cfg(debug_assertions)]
    if let Some(manifest) = option_env!("CARGO_MANIFEST_DIR") {
        candidates.push(
            PathBuf::from(manifest)
                .join("..")
                .join("..")
                .join("extensions")
                .join("shieldplus-browser"),
        );
    }
    candidates
        .into_iter()
        .find(|p| p.join("manifest.json").is_file())
}
