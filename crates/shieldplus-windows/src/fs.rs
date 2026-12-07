use std::{
    ffi::c_void,
    fs, io,
    path::{Component, Path, PathBuf, Prefix},
    sync::atomic::{AtomicBool, Ordering},
};

use shieldplus_contracts::{
    protection::RemovableDevice, scan::ScanDriveInfo, utilities::ShredMediaKind,
};
use windows::{
    Win32::{
        Foundation::{
            CloseHandle, ERROR_CANCELLED, ERROR_IO_PENDING, FILETIME, HANDLE, INVALID_HANDLE_VALUE,
            WAIT_OBJECT_0,
        },
        Storage::FileSystem::{
            BY_HANDLE_FILE_INFORMATION, CreateFileW, DELETE, FILE_ACTION_ADDED,
            FILE_ACTION_MODIFIED, FILE_ACTION_REMOVED, FILE_ACTION_RENAMED_NEW_NAME,
            FILE_ACTION_RENAMED_OLD_NAME, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_HIDDEN,
            FILE_ATTRIBUTE_READONLY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_DISPOSITION_INFO,
            FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_FLAG_OVERLAPPED,
            FILE_LIST_DIRECTORY, FILE_NAME_NORMALIZED, FILE_NOTIFY_CHANGE_DIR_NAME,
            FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_NOTIFY_INFORMATION,
            FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_MODE, FILE_SHARE_READ,
            FILE_SHARE_WRITE, FileDispositionInfo, FindFirstVolumeW, FindNextVolumeW,
            FindVolumeClose, GetDiskFreeSpaceExW, GetDriveTypeW, GetFileInformationByHandle,
            GetFinalPathNameByHandleW, GetLongPathNameW, GetVolumeInformationW,
            GetVolumePathNamesForVolumeNameW, OPEN_EXISTING, ReadDirectoryChangesW,
            SetFileInformationByHandle,
        },
        System::{
            Com::{
                CLSCTX_ALL, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance,
                CoInitializeEx, CoTaskMemFree, CoUninitialize,
            },
            IO::{CancelIoEx, DeviceIoControl, GetOverlappedResult, OVERLAPPED},
            Ioctl::{
                DEVICE_SEEK_PENALTY_DESCRIPTOR, IOCTL_STORAGE_QUERY_PROPERTY,
                PropertyStandardQuery, STORAGE_PROPERTY_QUERY, StorageDeviceSeekPenaltyProperty,
            },
            Threading::{CreateEventW, WaitForSingleObject},
        },
        UI::Shell::{
            Common::COMDLG_FILTERSPEC, FOS_ALLOWMULTISELECT, FOS_FILEMUSTEXIST,
            FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS,
            FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH,
        },
    },
    core::PCWSTR,
};

use crate::{from_wide_nul, wide_null};

const DRIVE_REMOVABLE_TYPE: u32 = 2;
const DRIVE_FIXED_TYPE: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileIdentity {
    pub volume_serial: u32,
    pub file_index: u64,
    pub size_bytes: u64,
    pub modified_unix_seconds: u64,
    pub is_reparse_point: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CleanupFileIdentity {
    volume_and_index: (u32, u32, u32),
    creation_time: (u32, u32),
    write_time: (u32, u32),
    pub size_bytes: u64,
    pub modified_unix_seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsWatchAction {
    Added,
    Removed,
    Modified,
    RenamedOld,
    RenamedNew,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsWatchEvent {
    pub action: FsWatchAction,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsWatchBatch {
    pub events: Vec<FsWatchEvent>,
    pub overflowed: bool,
}

/// Checks whether a filesystem path is a reparse point (junction or symlink) without following it.
#[must_use]
pub fn is_reparse_point(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| is_metadata_reparse_point(&meta))
}

/// Checks whether already-loaded `Metadata` carries `FILE_ATTRIBUTE_REPARSE_POINT` without extra syscalls.
#[must_use]
pub fn is_metadata_reparse_point(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0) != 0
}

/// Checks whether a path carries `FILE_ATTRIBUTE_HIDDEN` without following reparse points (`E13-F02`).
#[must_use]
pub fn is_hidden_file(path: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    fs::symlink_metadata(path)
        .is_ok_and(|meta| (meta.file_attributes() & FILE_ATTRIBUTE_HIDDEN.0) != 0)
}

/// Reads stable Windows file identity using `FILE_FLAG_OPEN_REPARSE_POINT` so symlinks are never traversed.
///
/// # Errors
/// Returns an `io::Error` if the handle cannot be opened or queried.
pub fn inspect_file_identity(path: &Path) -> io::Result<FileIdentity> {
    let wide = wide_null(path);
    // SAFETY: `wide` is NUL-terminated UTF-16; `FILE_FLAG_OPEN_REPARSE_POINT` prevents following links.
    #[allow(unsafe_code)]
    let handle = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            None,
        )
    }
    .map_err(|e| io::Error::other(e.to_string()))?;
    if handle.is_invalid() {
        return Err(io::Error::last_os_error());
    }
    let _guard = OwnedHandle(handle);

    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: `handle` is an open file/directory handle.
    #[allow(unsafe_code)]
    unsafe {
        GetFileInformationByHandle(handle, &raw mut info)
            .map_err(|e| io::Error::other(e.to_string()))?;
    }

    let file_index = (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow);
    let size_bytes = (u64::from(info.nFileSizeHigh) << 32) | u64::from(info.nFileSizeLow);
    let modified_unix_seconds = filetime_to_unix_seconds(info.ftLastWriteTime);
    let is_reparse_point = (info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT.0) != 0;

    Ok(FileIdentity {
        volume_serial: info.dwVolumeSerialNumber,
        file_index,
        size_bytes,
        modified_unix_seconds,
        is_reparse_point,
    })
}

/// Returns the identity of an ordinary, single-link file that can be opened exclusively for cleanup.
///
/// # Errors
/// Returns an error for files outside the approved path form, changed paths, or unavailable files.
pub fn cleanup_file_identity(path: &Path) -> io::Result<CleanupFileIdentity> {
    open_cleanup_file(path).map(|(_, identity)| identity)
}

/// Deletes the exact file represented by the reviewed identity using its validated Windows handle.
///
/// # Errors
/// Returns an error when the file is unavailable, changed, or the operating system refuses deletion.
pub fn remove_reviewed_file(path: &Path, expected: &CleanupFileIdentity) -> io::Result<u64> {
    let (handle, current) = open_cleanup_file(path)?;
    if &current != expected {
        return Err(io::Error::other("The file changed after preview."));
    }
    let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY: The open handle has DELETE access and the initialized disposition lives through the call.
    #[allow(unsafe_code)]
    unsafe {
        SetFileInformationByHandle(
            handle.0,
            FileDispositionInfo,
            (&raw const disposition).cast(),
            u32::try_from(size_of::<FILE_DISPOSITION_INFO>()).unwrap_or_default(),
        )
    }
    .map_err(|reason| io::Error::other(reason.to_string()))?;
    Ok(current.size_bytes)
}

fn open_cleanup_file(path: &Path) -> io::Result<(OwnedHandle, CleanupFileIdentity)> {
    let mut parts = path.components();
    let valid = matches!(parts.next(), Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
        && parts.next() == Some(Component::RootDir)
        && parts.all(|part| matches!(part, Component::Normal(name) if !name.to_string_lossy().contains([':', '\0'])));
    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "File is outside the cleanup path policy.",
        )
    };
    if !valid {
        return Err(invalid());
    }
    let wide = wide_null(path);
    let mut name = vec![0; 32_768];
    // SAFETY: The input is NUL-terminated and the output owns the full writable buffer.
    #[allow(unsafe_code)]
    let requested_len =
        unsafe { GetLongPathNameW(PCWSTR(wide.as_ptr()), Some(&mut name)) } as usize;
    if requested_len == 0 || requested_len >= name.len() {
        return Err(invalid());
    }
    let requested = String::from_utf16(&name[..requested_len]).map_err(|_| invalid())?;
    // SAFETY: The path is NUL-terminated, the existing-file flag prevents creation, and the final
    // path and file identity are checked against this same exclusive handle before any deletion.
    #[allow(unsafe_code)]
    let handle = OwnedHandle(
        unsafe {
            CreateFileW(
                PCWSTR(wide.as_ptr()),
                (DELETE | FILE_READ_ATTRIBUTES).0,
                FILE_SHARE_MODE(0),
                None,
                OPEN_EXISTING,
                FILE_FLAG_OPEN_REPARSE_POINT,
                None,
            )
        }
        .map_err(|reason| io::Error::other(reason.to_string()))?,
    );
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: The handle is open and both outputs are writable buffers with known sizes.
    #[allow(unsafe_code)]
    let len = unsafe {
        GetFileInformationByHandle(handle.0, &raw mut info)
            .map_err(|reason| io::Error::other(reason.to_string()))?;
        usize::try_from(GetFinalPathNameByHandleW(
            handle.0,
            &mut name,
            FILE_NAME_NORMALIZED,
        ))
        .map_err(|_| invalid())?
    };
    let forbidden =
        FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_READONLY;
    if info.nNumberOfLinks != 1
        || info.dwFileAttributes & forbidden.0 != 0
        || len == 0
        || len >= name.len()
    {
        return Err(invalid());
    }
    let resolved = String::from_utf16(&name[..len]).map_err(|_| invalid())?;
    if !resolved.strip_prefix(r"\\?\").is_some_and(|value| {
        value.eq_ignore_ascii_case(requested.strip_prefix(r"\\?\").unwrap_or(&requested))
    }) {
        return Err(invalid());
    }
    let tuple = |time: FILETIME| (time.dwHighDateTime, time.dwLowDateTime);
    let identity = CleanupFileIdentity {
        volume_and_index: (
            info.dwVolumeSerialNumber,
            info.nFileIndexHigh,
            info.nFileIndexLow,
        ),
        creation_time: tuple(info.ftCreationTime),
        write_time: tuple(info.ftLastWriteTime),
        size_bytes: (u64::from(info.nFileSizeHigh) << 32) | u64::from(info.nFileSizeLow),
        modified_unix_seconds: filetime_to_unix_seconds(info.ftLastWriteTime),
    };
    Ok((handle, identity))
}

/// Detects whether a file's backing volume is HDD, SSD, removable, or unknown.
/// SSD/NVMe reports `IncursSeekPenalty == false` via `IOCTL_STORAGE_QUERY_PROPERTY`.
#[must_use]
pub fn detect_media_kind(path: &Path) -> ShredMediaKind {
    let Some(drive_root) = extract_drive_root(path) else {
        return ShredMediaKind::Unknown;
    };
    let root_wide = wide_null(&drive_root);
    // SAFETY: `root_wide` is NUL-terminated UTF-16 like `C:\`.
    #[allow(unsafe_code)]
    let drive_type = unsafe { GetDriveTypeW(PCWSTR(root_wide.as_ptr())) };
    if drive_type == DRIVE_REMOVABLE_TYPE {
        return ShredMediaKind::Removable;
    }

    let volume_device = format!(r"\\.\{}:", drive_root.chars().next().unwrap_or('C'));
    let volume_wide = wide_null(&volume_device);
    // SAFETY: `volume_wide` is NUL-terminated; opening with `dwDesiredAccess = 0` queries metadata safely.
    #[allow(unsafe_code)]
    let handle = unsafe {
        CreateFileW(
            PCWSTR(volume_wide.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
    };
    let Ok(handle) = handle else {
        return ShredMediaKind::Unknown;
    };
    let _guard = OwnedHandle(handle);

    let query = STORAGE_PROPERTY_QUERY {
        PropertyId: StorageDeviceSeekPenaltyProperty,
        QueryType: PropertyStandardQuery,
        AdditionalParameters: [0],
    };
    let mut desc = DEVICE_SEEK_PENALTY_DESCRIPTOR::default();
    let mut returned = 0_u32;
    // SAFETY: `query` and `desc` match `IOCTL_STORAGE_QUERY_PROPERTY` input/output sizes.
    #[allow(unsafe_code)]
    let ok = unsafe {
        DeviceIoControl(
            handle,
            IOCTL_STORAGE_QUERY_PROPERTY,
            Some((&raw const query).cast::<c_void>()),
            u32::try_from(size_of::<STORAGE_PROPERTY_QUERY>()).unwrap_or(0),
            Some((&raw mut desc).cast::<c_void>()),
            u32::try_from(size_of::<DEVICE_SEEK_PENALTY_DESCRIPTOR>()).unwrap_or(0),
            Some(&raw mut returned),
            None,
        )
    };
    if ok.is_err() {
        return ShredMediaKind::Unknown;
    }
    if desc.IncursSeekPenalty {
        ShredMediaKind::Hdd
    } else {
        ShredMediaKind::Ssd
    }
}

/// Returns total and available free bytes for the volume containing `path`.
#[must_use]
pub fn query_disk_space(path: &Path) -> Option<(u64, u64)> {
    let wide = wide_null(path);
    let mut free_available = 0_u64;
    let mut total_bytes = 0_u64;
    let mut total_free = 0_u64;
    // SAFETY: `wide` is NUL-terminated; pointers point to stack integers.
    #[allow(unsafe_code)]
    let res = unsafe {
        GetDiskFreeSpaceExW(
            PCWSTR(wide.as_ptr()),
            Some(&raw mut free_available),
            Some(&raw mut total_bytes),
            Some(&raw mut total_free),
        )
    };
    res.ok().map(|()| (total_bytes, free_available))
}

/// Enumerates accessible fixed and removable drive roots with labels and capacity (`E15-F02`).
#[must_use]
pub fn list_scan_drives() -> Vec<ScanDriveInfo> {
    let mut drives = Vec::new();
    for root in enumerate_fixed_drives() {
        let root_str = root.to_string_lossy().into_owned();
        let wide = wide_null(&root_str);
        let (raw_label, _) = query_volume_label_and_serial(&wide);
        let (total_bytes, free_bytes) = query_disk_space(&root).unwrap_or((0, 0));
        let letter = root_str.trim_end_matches(['\\', ':']);
        let label = if raw_label.is_empty() {
            format!("Local Disk ({letter}:)")
        } else {
            format!("{raw_label} ({letter}:)")
        };
        drives.push(ScanDriveInfo {
            root_path: root_str,
            label,
            drive_kind: "fixed".to_owned(),
            total_bytes,
            free_bytes,
        });
    }
    for dev in enumerate_removable_volumes() {
        let mount = PathBuf::from(&dev.mount_point);
        let (total_bytes, free_bytes) = query_disk_space(&mount).unwrap_or((0, 0));
        drives.push(ScanDriveInfo {
            root_path: dev.mount_point.clone(),
            label: format!("{} ({})", dev.label, dev.mount_point.trim_end_matches('\\')),
            drive_kind: "removable".to_owned(),
            total_bytes,
            free_bytes,
        });
    }
    drives
}

/// Opens a native Windows file or folder chooser via `IFileOpenDialog` (`E15-F02`).
///
/// # Errors
/// Returns an `io::Error` if COM initialization or dialog creation fails; cancellation returns `Ok(Vec::new())`.
pub fn pick_native_targets(
    pick_folders: bool,
    allow_multi: bool,
    zip_filter_only: bool,
) -> io::Result<Vec<String>> {
    struct ComScope(bool);
    impl Drop for ComScope {
        fn drop(&mut self) {
            if self.0 {
                // SAFETY: Paired with successful `CoInitializeEx` on this thread.
                #[allow(unsafe_code)]
                unsafe {
                    CoUninitialize();
                }
            }
        }
    }

    // SAFETY: STA COM initialized cleanly for modal Shell common item dialog.
    #[allow(unsafe_code)]
    let com_hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    let _com_scope = ComScope(com_hr.is_ok());

    // SAFETY: Standard in-proc Windows shell dialog CLSID (`FileOpenDialog`).
    #[allow(unsafe_code)]
    let dialog: IFileOpenDialog = unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL) }
        .map_err(|e| io::Error::other(e.to_string()))?;

    let mut opts = FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR | FOS_PATHMUSTEXIST;
    if pick_folders {
        opts |= FOS_PICKFOLDERS;
    } else {
        opts |= FOS_FILEMUSTEXIST;
    }
    if allow_multi {
        opts |= FOS_ALLOWMULTISELECT;
    }

    // SAFETY: `dialog` is a valid initialized `IFileOpenDialog` COM object.
    #[allow(unsafe_code)]
    unsafe {
        dialog
            .SetOptions(opts)
            .map_err(|e| io::Error::other(e.to_string()))?;
        if zip_filter_only {
            let label = wide_null("Signed Update Archive (*.zip)");
            let pattern = wide_null("*.zip");
            let spec = [COMDLG_FILTERSPEC {
                pszName: PCWSTR(label.as_ptr()),
                pszSpec: PCWSTR(pattern.as_ptr()),
            }];
            let _ = dialog.SetFileTypes(&spec);
        }
        if let Err(err) = dialog.Show(None) {
            if err.code() == ERROR_CANCELLED.to_hresult() {
                return Ok(Vec::new());
            }
            return Err(io::Error::other(err.to_string()));
        }
        let results = dialog
            .GetResults()
            .map_err(|e| io::Error::other(e.to_string()))?;
        let count = results
            .GetCount()
            .map_err(|e| io::Error::other(e.to_string()))?;
        let mut selected = Vec::with_capacity(count as usize);
        for idx in 0..count {
            let item = results
                .GetItemAt(idx)
                .map_err(|e| io::Error::other(e.to_string()))?;
            let pwstr = item
                .GetDisplayName(SIGDN_FILESYSPATH)
                .map_err(|e| io::Error::other(e.to_string()))?;
            let path = pwstr.to_string().unwrap_or_default();
            CoTaskMemFree(Some(pwstr.0.cast()));
            if !path.is_empty() {
                selected.push(path);
            }
        }
        Ok(selected)
    }
}

/// Enumerates accessible local fixed drive roots (`C:\`, `D:\`, ...).
#[must_use]
pub fn enumerate_fixed_drives() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for letter in b'A'..=b'Z' {
        let root = format!("{}:\\", char::from(letter));
        let wide = wide_null(&root);
        // SAFETY: `wide` is NUL-terminated drive root string.
        #[allow(unsafe_code)]
        let kind = unsafe { GetDriveTypeW(PCWSTR(wide.as_ptr())) };
        if kind == DRIVE_FIXED_TYPE {
            let path = PathBuf::from(root);
            if path.exists() {
                roots.push(path);
            }
        }
    }
    roots
}

/// Enumerates currently mounted removable volumes with stable volume GUID identities.
#[must_use]
pub fn enumerate_removable_volumes() -> Vec<RemovableDevice> {
    let mut devices = Vec::new();
    let mut name_buf = vec![0_u16; 1024];
    // SAFETY: `name_buf` has 1024 UTF-16 code units for `FindFirstVolumeW`.
    #[allow(unsafe_code)]
    let find_handle = unsafe { FindFirstVolumeW(&mut name_buf) };
    let Ok(find_handle) = find_handle else {
        return devices;
    };

    loop {
        let volume_guid = from_wide_nul(&name_buf);
        let wide_vol = wide_null(&volume_guid);
        // SAFETY: `wide_vol` is a NUL-terminated volume GUID path.
        #[allow(unsafe_code)]
        let drive_type = unsafe { GetDriveTypeW(PCWSTR(wide_vol.as_ptr())) };
        if drive_type == DRIVE_REMOVABLE_TYPE {
            let mount_point = query_first_mount_path(&wide_vol);
            if let Some(mount_point) = mount_point {
                let (label, serial) = query_volume_label_and_serial(&wide_vol);
                devices.push(RemovableDevice {
                    volume_id: volume_guid.clone(),
                    device_id: format!("vol-{serial:08x}"),
                    label: if label.is_empty() {
                        "Removable Drive".to_owned()
                    } else {
                        label
                    },
                    mount_point,
                    bus_type: "USB/Removable".to_owned(),
                    scan_status: "Ready".to_owned(),
                    last_scanned_unix_seconds: None,
                });
            }
        }
        name_buf.fill(0);
        // SAFETY: `find_handle` is a valid volume search handle.
        #[allow(unsafe_code)]
        let next = unsafe { FindNextVolumeW(find_handle, &mut name_buf) };
        if next.is_err() {
            break;
        }
    }

    // SAFETY: `find_handle` was opened by `FindFirstVolumeW`.
    #[allow(unsafe_code)]
    unsafe {
        let _ = FindVolumeClose(find_handle);
    }
    devices
}

/// Watches one directory tree using `ReadDirectoryChangesW` with bounded blocking waits
/// and reports `overflowed = true` whenever the OS buffer overflows so callers can reconcile.
///
/// # Errors
/// Returns an `io::Error` if the directory cannot be opened for monitoring.
pub fn run_directory_watcher(
    root: &Path,
    stop: &AtomicBool,
    watch_subtree: bool,
    mut on_batch: impl FnMut(FsWatchBatch),
) -> io::Result<()> {
    let wide = wide_null(root);
    // SAFETY: `wide` is NUL-terminated; opening directory with `FILE_LIST_DIRECTORY` and `OVERLAPPED`.
    #[allow(unsafe_code)]
    let dir_handle = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            FILE_LIST_DIRECTORY.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED,
            None,
        )
    }
    .map_err(|e| io::Error::other(e.to_string()))?;
    if dir_handle.is_invalid() {
        return Err(io::Error::last_os_error());
    }
    let _dir_guard = OwnedHandle(dir_handle);

    // SAFETY: Creates an auto-reset unnamed Win32 event object.
    #[allow(unsafe_code)]
    let event = unsafe { CreateEventW(None, false, false, None) }
        .map_err(|e| io::Error::other(e.to_string()))?;
    let _event_guard = OwnedHandle(event);

    let mut buffer = vec![0_u8; 64 * 1024];
    while !stop.load(Ordering::Relaxed) {
        if let Some(batch) =
            poll_watch_batch(dir_handle, event, root, &mut buffer, stop, watch_subtree)?
        {
            on_batch(batch);
        }
    }
    Ok(())
}

fn poll_watch_batch(
    dir_handle: HANDLE,
    event: HANDLE,
    root: &Path,
    buffer: &mut [u8],
    stop: &AtomicBool,
    watch_subtree: bool,
) -> io::Result<Option<FsWatchBatch>> {
    let notify_filter =
        FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_DIR_NAME | FILE_NOTIFY_CHANGE_LAST_WRITE;
    let mut overlapped = OVERLAPPED {
        hEvent: event,
        ..OVERLAPPED::default()
    };
    let mut bytes_returned = 0_u32;
    // SAFETY: `dir_handle` is valid overlapped handle; `buffer` and `overlapped` stay pinned during wait.
    #[allow(unsafe_code)]
    let start = unsafe {
        ReadDirectoryChangesW(
            dir_handle,
            buffer.as_mut_ptr().cast::<c_void>(),
            u32::try_from(buffer.len()).unwrap_or(65_536),
            watch_subtree,
            notify_filter,
            Some(&raw mut bytes_returned),
            Some(&raw mut overlapped),
            None,
        )
    };
    if let Err(err) = start
        && err.code() != ERROR_IO_PENDING.to_hresult()
    {
        return Err(io::Error::other(err.to_string()));
    }

    loop {
        if stop.load(Ordering::Relaxed) {
            // SAFETY: Cancels pending overlapped I/O before returning so `buffer` is never accessed after drop.
            #[allow(unsafe_code)]
            unsafe {
                let _ = CancelIoEx(dir_handle, Some(&raw const overlapped));
                let _ = GetOverlappedResult(
                    dir_handle,
                    &raw const overlapped,
                    &raw mut bytes_returned,
                    true,
                );
            }
            return Ok(None);
        }
        // SAFETY: `event` is a valid event handle.
        #[allow(unsafe_code)]
        if unsafe { WaitForSingleObject(event, 200) } == WAIT_OBJECT_0 {
            break;
        }
    }

    // SAFETY: Overlapped wait signaled completion; query transferred bytes.
    #[allow(unsafe_code)]
    let result = unsafe {
        GetOverlappedResult(
            dir_handle,
            &raw const overlapped,
            &raw mut bytes_returned,
            false,
        )
    };
    let batch = match result {
        Ok(()) if bytes_returned > 0 => FsWatchBatch {
            events: parse_notify_buffer(root, &buffer[..bytes_returned as usize]),
            overflowed: false,
        },
        Ok(()) | Err(_) => FsWatchBatch {
            events: Vec::new(),
            overflowed: true,
        },
    };
    Ok(Some(batch))
}

fn parse_notify_buffer(root: &Path, data: &[u8]) -> Vec<FsWatchEvent> {
    let mut events = Vec::new();
    let mut offset = 0_usize;
    let file_name_offset = std::mem::offset_of!(FILE_NOTIFY_INFORMATION, FileName);
    while offset + size_of::<FILE_NOTIFY_INFORMATION>() <= data.len() {
        // SAFETY: `offset` is bounds-checked to contain `FILE_NOTIFY_INFORMATION`; read unaligned safely.
        #[allow(unsafe_code)]
        let record = unsafe {
            data.as_ptr()
                .add(offset)
                .cast::<FILE_NOTIFY_INFORMATION>()
                .read_unaligned()
        };
        let name_bytes = record.FileNameLength as usize;
        let name_start = offset + file_name_offset;
        let name_end = name_start.saturating_add(name_bytes);
        if name_end <= data.len() {
            let mut u16_units = Vec::with_capacity(name_bytes / 2);
            let (chunks, _) = data[name_start..name_end].as_chunks::<2>();
            for &chunk in chunks {
                u16_units.push(u16::from_le_bytes(chunk));
            }
            let rel = String::from_utf16_lossy(&u16_units);
            let action = match record.Action {
                FILE_ACTION_ADDED => Some(FsWatchAction::Added),
                FILE_ACTION_REMOVED => Some(FsWatchAction::Removed),
                FILE_ACTION_MODIFIED => Some(FsWatchAction::Modified),
                FILE_ACTION_RENAMED_OLD_NAME => Some(FsWatchAction::RenamedOld),
                FILE_ACTION_RENAMED_NEW_NAME => Some(FsWatchAction::RenamedNew),
                _ => None,
            };
            if let Some(action) = action {
                events.push(FsWatchEvent {
                    action,
                    path: root.join(rel),
                });
            }
        }
        if record.NextEntryOffset == 0 {
            break;
        }
        offset = offset.saturating_add(record.NextEntryOffset as usize);
    }
    events
}

fn query_first_mount_path(wide_vol: &[u16]) -> Option<String> {
    let mut buf = vec![0_u16; 512];
    let mut returned = 0_u32;
    // SAFETY: `wide_vol` is NUL-terminated; `buf` holds up to 512 UTF-16 units.
    #[allow(unsafe_code)]
    let ok = unsafe {
        GetVolumePathNamesForVolumeNameW(
            PCWSTR(wide_vol.as_ptr()),
            Some(&mut buf),
            &raw mut returned,
        )
    };
    if ok.is_err() {
        return None;
    }
    let path = from_wide_nul(&buf);
    (!path.is_empty()).then_some(path)
}

fn query_volume_label_and_serial(wide_vol: &[u16]) -> (String, u32) {
    let mut label_buf = [0_u16; 260];
    let mut serial = 0_u32;
    // SAFETY: `wide_vol` is NUL-terminated; output buffers are sized appropriately.
    #[allow(unsafe_code)]
    let ok = unsafe {
        GetVolumeInformationW(
            PCWSTR(wide_vol.as_ptr()),
            Some(&mut label_buf),
            Some(&raw mut serial),
            None,
            None,
            None,
        )
    };
    if ok.is_ok() {
        (from_wide_nul(&label_buf), serial)
    } else {
        (String::new(), 0)
    }
}

fn extract_drive_root(path: &Path) -> Option<String> {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(path)
    };
    let text = abs.to_string_lossy();
    let stripped = text.strip_prefix(r"\\?\").unwrap_or(&text);
    let bytes = stripped.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        Some(format!("{}:\\", char::from(bytes[0]).to_ascii_uppercase()))
    } else {
        None
    }
}

fn filetime_to_unix_seconds(ft: FILETIME) -> u64 {
    const WINDOWS_EPOCH_DIFF_100NS: u64 = 116_444_736_000_000_000;
    let ticks = (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime);
    ticks
        .saturating_sub(WINDOWS_EPOCH_DIFF_100NS)
        .checked_div(10_000_000)
        .unwrap_or(0)
}

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() && self.0 != INVALID_HANDLE_VALUE {
            // SAFETY: Handle is exclusively owned.
            #[allow(unsafe_code)]
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}
