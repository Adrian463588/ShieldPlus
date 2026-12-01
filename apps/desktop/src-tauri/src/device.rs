use shieldplus_contracts::scan::{ApiError, ApiErrorCode};
use shieldplus_windows::integrity::{self, SavedBaseline};
use tauri::{Manager, State, WebviewWindow};
use tokio::sync::Mutex;

#[derive(Default)]
pub struct DeviceRequests(Mutex<()>);

fn error(code: ApiErrorCode, message: impl Into<String>) -> ApiError {
    ApiError {
        code,
        message: message.into(),
    }
}

#[tauri::command]
pub async fn inspect_local_file(
    requests: State<'_, DeviceRequests>,
    path: String,
) -> Result<shieldplus_windows::inspection::FileObservation, ApiError> {
    if path.is_empty() || path.len() > 4096 {
        return Err(error(
            ApiErrorCode::InvalidInput,
            "Choose a file to inspect.",
        ));
    }
    let _slot = requests
        .0
        .try_lock()
        .map_err(|_| error(ApiErrorCode::Busy, "Device inspection is already running."))?;
    tauri::async_runtime::spawn_blocking(move || {
        shieldplus_windows::inspection::observe_file(std::path::Path::new(&path))
            .map_err(|reason| match reason.kind() {
                std::io::ErrorKind::InvalidInput => error(ApiErrorCode::InvalidInput, reason.to_string()),
                std::io::ErrorKind::PermissionDenied => error(ApiErrorCode::Unauthorized, "This file could not be opened for reading."),
                _ => error(ApiErrorCode::InvalidState, "The file could not be inspected. Check the path and close any application writing to it."),
            })
    })
    .await
    .map_err(|_| error(ApiErrorCode::Internal, "The file inspection did not finish."))?
}

#[tauri::command]
pub async fn get_device_sample(
    requests: State<'_, DeviceRequests>,
) -> Result<shieldplus_windows::inspection::DeviceSnapshot, ApiError> {
    let _slot = requests
        .0
        .try_lock()
        .map_err(|_| error(ApiErrorCode::Busy, "Device inspection is already running."))?;
    tauri::async_runtime::spawn_blocking(shieldplus_windows::inspection::sample_device)
        .await
        .map_err(|_| {
            error(
                ApiErrorCode::Internal,
                "The resource sample did not finish.",
            )
        })
}

#[tauri::command]
pub async fn get_software_inventory(
    requests: State<'_, DeviceRequests>,
) -> Result<Vec<shieldplus_windows::system::InstalledSoftware>, ApiError> {
    let _slot = requests
        .0
        .try_lock()
        .map_err(|_| error(ApiErrorCode::Busy, "Device inspection is already running."))?;
    tauri::async_runtime::spawn_blocking(|| {
        shieldplus_windows::system::installed_software_inventory(512)
    })
    .await
    .map_err(|_| {
        error(
            ApiErrorCode::Internal,
            "The software inventory did not finish.",
        )
    })
}

fn integrity_directory(window: &WebviewWindow) -> Result<std::path::PathBuf, ApiError> {
    if window.label() != "main" {
        return Err(error(
            ApiErrorCode::Unauthorized,
            "Open the main ShieldPlus window.",
        ));
    }
    window.path().app_local_data_dir().map_err(|_| {
        error(
            ApiErrorCode::Internal,
            "Local baseline storage is unavailable.",
        )
    })
}

fn integrity_error(reason: &std::io::Error) -> ApiError {
    match reason.kind() {
        std::io::ErrorKind::InvalidInput => error(ApiErrorCode::Conflict, reason.to_string()),
        std::io::ErrorKind::InvalidData => error(
            ApiErrorCode::InvalidState,
            "Saved baseline could not be read. Remove it and inspect the file again.",
        ),
        std::io::ErrorKind::NotFound => {
            error(ApiErrorCode::InvalidInput, "The file no longer exists.")
        }
        _ => error(
            ApiErrorCode::Internal,
            "Unable to access the file or saved baseline.",
        ),
    }
}

#[tauri::command]
pub async fn get_integrity_baseline(
    window: WebviewWindow,
) -> Result<Option<SavedBaseline>, ApiError> {
    let directory = integrity_directory(&window)?;
    tauri::async_runtime::spawn_blocking(move || {
        integrity::load(&directory).map_err(|reason| integrity_error(&reason))
    })
    .await
    .map_err(|_| error(ApiErrorCode::Internal, "Could not load the saved baseline."))?
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BaselineApproval {
    path: String,
    sha256: String,
    revision: Option<uuid::Uuid>,
}

#[tauri::command]
pub async fn save_integrity_baseline(
    window: WebviewWindow,
    requests: State<'_, DeviceRequests>,
    approval: BaselineApproval,
) -> Result<SavedBaseline, ApiError> {
    if approval.path.is_empty()
        || approval.path.len() > 4096
        || approval.sha256.len() != 64
        || !approval.sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(error(
            ApiErrorCode::InvalidInput,
            "Inspect a file before approving its baseline.",
        ));
    }
    let directory = integrity_directory(&window)?;
    let _slot = requests
        .0
        .try_lock()
        .map_err(|_| error(ApiErrorCode::Busy, "Device inspection is already running."))?;
    tauri::async_runtime::spawn_blocking(move || {
        let revision = approval.revision.map(|value| value.to_string());
        integrity::approve(
            &directory,
            std::path::Path::new(&approval.path),
            &approval.sha256,
            revision.as_deref(),
            &uuid::Uuid::new_v4().to_string(),
        )
        .map_err(|reason| integrity_error(&reason))
    })
    .await
    .map_err(|_| {
        error(
            ApiErrorCode::Internal,
            "Could not save the approved baseline.",
        )
    })?
}

#[tauri::command]
pub async fn remove_integrity_baseline(
    window: WebviewWindow,
    revision: Option<uuid::Uuid>,
) -> Result<(), ApiError> {
    let directory = integrity_directory(&window)?;
    tauri::async_runtime::spawn_blocking(move || {
        let revision = revision.map(|value| value.to_string());
        integrity::forget(&directory, revision.as_deref())
            .map_err(|reason| integrity_error(&reason))
    })
    .await
    .map_err(|_| {
        error(
            ApiErrorCode::Internal,
            "Could not remove the saved baseline.",
        )
    })?
}
