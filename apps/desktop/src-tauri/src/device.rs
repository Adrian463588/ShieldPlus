use shieldplus_contracts::scan::{ApiError, ApiErrorCode};
use tauri::State;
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
