use std::{
    collections::{HashMap, HashSet},
    env,
    fs::{self, OpenOptions},
    io::{Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::SystemTime,
};

use shieldplus_contracts::{
    ipc::{ServiceOperation, ServiceReply},
    scan::{ApiError, ApiErrorCode},
    utilities::{
        CleanupCandidate, CleanupCategory, CleanupOptions, CleanupOutcome, CleanupPreview,
        ShredMediaKind, ShredOutcome, ShredPreview, ShredPreviewItem, StorageAnalysis,
        StorageEntry,
    },
};
use shieldplus_storage::redact_sensitive_paths;
use shieldplus_windows::{
    fs::{detect_media_kind, is_hidden_file, is_reparse_point, query_disk_space},
    system::{
        empty_recycle_bin, list_drivers, list_startup_items, query_hardware_metrics,
        query_recycle_bin, query_windows_updates, read_installed_software_detailed,
        set_startup_item_enabled,
    },
};
use uuid::Uuid;

use super::map_storage_err;
use crate::state::{ServiceContext, now_unix_seconds};

const PREVIEW_TTL_SECONDS: u64 = 900;
const MAX_SCAN_ENTRIES_PER_DIR: usize = 4_000;
const MIN_TEMP_AGE_SECONDS: u64 = 60;

/// Dispatches system optimization, storage analysis, startup control, shredder, WUA, drivers, events, and settings.
///
/// # Errors
/// Returns `ApiError` on invalid paths, expired previews, revision conflicts, or I/O failures.
pub fn handle(ctx: &Arc<ServiceContext>, op: ServiceOperation) -> Result<ServiceReply, ApiError> {
    match op {
        ServiceOperation::PreviewCleanup => {
            Ok(preview_cleanup_with_options(ctx, CleanupOptions::default()))
        }
        ServiceOperation::PreviewCleanupWithOptions { options } => {
            Ok(preview_cleanup_with_options(ctx, options))
        }
        ServiceOperation::ExecuteCleanup {
            preview_id,
            candidate_ids,
        } => execute_cleanup(ctx, &preview_id, &candidate_ids),
        ServiceOperation::EmptyRecycleBin { confirmed: true } => execute_empty_recycle_bin(ctx),
        ServiceOperation::AnalyzeStorage { root_path } => analyze_storage(root_path),
        ServiceOperation::ListStartupItems => Ok(ServiceReply::StartupItems(list_startup_items())),
        ServiceOperation::SetStartupItemEnabled { id, enabled } => {
            set_startup_item_enabled(&id, enabled).map_err(|e| ApiError {
                code: ApiErrorCode::InvalidInput,
                message: e,
            })?;
            ctx.log_event(
                "utilities",
                "info",
                "Startup entry updated",
                &format!("Set startup entry {id} enabled={enabled}"),
            );
            Ok(ServiceReply::StartupItems(list_startup_items()))
        }
        ServiceOperation::PreviewShred { paths } => preview_shred(ctx, &paths),
        ServiceOperation::ExecuteShred { preview_id, .. } => execute_shred(ctx, &preview_id),
        ServiceOperation::CheckWindowsUpdates => {
            Ok(ServiceReply::WindowsUpdates(query_windows_updates()))
        }
        ServiceOperation::ListDrivers => Ok(ServiceReply::Drivers(list_drivers(128))),
        ServiceOperation::GetHardwareMetrics => {
            Ok(ServiceReply::HardwareMetrics(query_hardware_metrics()))
        }
        ServiceOperation::ListInstalledSoftware => Ok(ServiceReply::SoftwareInventory(
            read_installed_software_detailed(),
        )),
        ServiceOperation::ListActivityEvents { category, page } => {
            let page_res = ctx
                .storage
                .list_events(category.as_deref(), page)
                .map_err(map_storage_err)?;
            Ok(ServiceReply::ActivityPage(page_res))
        }
        ServiceOperation::ExportActivityEvents { redact_paths } => {
            export_activity(ctx, redact_paths)
        }
        ServiceOperation::ListNotifications => {
            let items = ctx.storage.list_notifications().map_err(map_storage_err)?;
            Ok(ServiceReply::Notifications(items))
        }
        ServiceOperation::MarkNotificationRead { id } => {
            ctx.storage
                .mark_notification_read(&id)
                .map_err(map_storage_err)?;
            let items = ctx.storage.list_notifications().map_err(map_storage_err)?;
            Ok(ServiceReply::Notifications(items))
        }
        ServiceOperation::GetSettings => {
            let settings = ctx.storage.get_settings().map_err(map_storage_err)?;
            Ok(ServiceReply::Settings(settings))
        }
        ServiceOperation::UpdateSettings {
            patch,
            expected_revision,
        } => {
            let updated = ctx
                .storage
                .update_settings(&patch, expected_revision)
                .map_err(map_storage_err)?;
            Ok(ServiceReply::Settings(updated))
        }
        _ => Err(ApiError {
            code: ApiErrorCode::Internal,
            message: "Unrouted utility operation".to_owned(),
        }),
    }
}

fn preview_cleanup_with_options(ctx: &ServiceContext, options: CleanupOptions) -> ServiceReply {
    let mut locations: Vec<(CleanupCategory, PathBuf, &str)> = Vec::new();
    let mut seen_dirs = HashSet::new();

    if let Some(temp) = env::var_os("TEMP") {
        let p = PathBuf::from(temp);
        if p.is_dir() && seen_dirs.insert(p.to_string_lossy().to_ascii_lowercase()) {
            locations.push((
                CleanupCategory::UserTemp,
                p,
                "User temporary files older than 60 seconds.",
            ));
        }
    }
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        let local_base = PathBuf::from(local);
        let dumps = local_base.join("CrashDumps");
        if dumps.is_dir() && seen_dirs.insert(dumps.to_string_lossy().to_ascii_lowercase()) {
            locations.push((
                CleanupCategory::AppCrashDumps,
                dumps,
                "Local application crash dump files.",
            ));
        }
        if options.include_browser_cache {
            for (sub, label) in [
                (
                    r"Microsoft\Edge\User Data\Default\Cache\Cache_Data",
                    "Microsoft Edge HTTP disk cache only (passwords, cookies, and sessions excluded).",
                ),
                (
                    r"Google\Chrome\User Data\Default\Cache\Cache_Data",
                    "Google Chrome HTTP disk cache only (passwords, cookies, and sessions excluded).",
                ),
            ] {
                let cache_dir = local_base.join(sub);
                if cache_dir.is_dir()
                    && !is_reparse_point(&cache_dir)
                    && seen_dirs.insert(cache_dir.to_string_lossy().to_ascii_lowercase())
                {
                    locations.push((CleanupCategory::BrowserCache, cache_dir, label));
                }
            }
        }
    }

    let now_sys = SystemTime::now();
    let now_unix = now_unix_seconds();
    let mut candidates = Vec::new();
    let mut path_map = HashMap::new();
    let mut skipped_count = 0_u64;
    let mut total_bytes = 0_u64;

    for (idx, (category, root, reason)) in locations.into_iter().enumerate() {
        if is_reparse_point(&root) || root.starts_with(&ctx.config.data_dir) {
            skipped_count += 1;
            continue;
        }
        let (files, bytes, skipped) = collect_cleanable_files(&root, &ctx.config.data_dir, now_sys);
        skipped_count += skipped;
        total_bytes += bytes;
        let id = format!("clean-{idx}-{}", Uuid::new_v4());
        candidates.push(CleanupCandidate {
            id: id.clone(),
            category,
            path: root.to_string_lossy().into_owned(),
            size_bytes: bytes,
            file_count: files.len() as u64,
            reason: reason.to_owned(),
        });
        path_map.insert(id, files);
    }

    let recycle_bin = options.include_recycle_bin.then(query_recycle_bin);
    let preview = CleanupPreview {
        preview_id: format!("prev-clean-{}", Uuid::new_v4()),
        created_at_unix_seconds: now_unix,
        total_bytes,
        skipped_count,
        candidates,
        recycle_bin,
    };

    if let Ok(mut guard) = ctx.previews.lock() {
        guard
            .cleanup_previews
            .retain(|_, (ts, _, _)| now_unix.saturating_sub(*ts) < PREVIEW_TTL_SECONDS);
        guard.cleanup_previews.insert(
            preview.preview_id.clone(),
            (now_unix, preview.clone(), path_map),
        );
    }
    ServiceReply::CleanupPreview(preview)
}

fn execute_empty_recycle_bin(ctx: &ServiceContext) -> Result<ServiceReply, ApiError> {
    let outcome = empty_recycle_bin().map_err(|msg| ApiError {
        code: ApiErrorCode::Internal,
        message: msg,
    })?;
    let _ = ctx
        .storage
        .record_maintenance_job("recycle_bin", &outcome.note, outcome.freed_bytes);
    ctx.log_event("utilities", "info", "Recycle Bin emptied", &outcome.note);
    Ok(ServiceReply::RecycleBinOutcome(outcome))
}

fn execute_cleanup(
    ctx: &ServiceContext,
    preview_id: &str,
    candidate_ids: &[String],
) -> Result<ServiceReply, ApiError> {
    let now = now_unix_seconds();
    let cached = {
        let mut guard = ctx.previews.lock().map_err(|_| ApiError {
            code: ApiErrorCode::Internal,
            message: "Preview cache lock poisoned".to_owned(),
        })?;
        guard.cleanup_previews.remove(preview_id)
    };
    let Some((created, _preview, path_map)) = cached else {
        return Err(ApiError {
            code: ApiErrorCode::Conflict,
            message: "Cleanup preview expired or already applied; run Preview again.".to_owned(),
        });
    };
    if now.saturating_sub(created) > PREVIEW_TTL_SECONDS {
        return Err(ApiError {
            code: ApiErrorCode::Conflict,
            message: "Cleanup preview expired; run Preview again.".to_owned(),
        });
    }

    let mut deleted_files = 0_u64;
    let mut freed_bytes = 0_u64;
    let mut skipped_files = 0_u64;
    let mut errors = Vec::new();

    for cid in candidate_ids {
        let Some(files) = path_map.get(cid) else {
            continue;
        };
        for file in files {
            if is_reparse_point(file) || file.starts_with(&ctx.config.data_dir) {
                skipped_files += 1;
                continue;
            }
            let size = fs::metadata(file).map_or(0, |m| m.len());
            match fs::remove_file(file) {
                Ok(()) => {
                    deleted_files += 1;
                    freed_bytes += size;
                }
                Err(err) => {
                    skipped_files += 1;
                    if errors.len() < 10 {
                        errors.push(format!("{}: {err}", file.display()));
                    }
                }
            }
        }
    }

    let _ = ctx.storage.record_maintenance_job(
        "cleanup",
        &format!("Removed {deleted_files} temporary file(s), freed {freed_bytes} bytes."),
        freed_bytes,
    );
    ctx.log_event(
        "utilities",
        "info",
        "Temporary cleanup finished",
        &format!("Removed {deleted_files} file(s), freed {freed_bytes} bytes."),
    );

    Ok(ServiceReply::CleanupOutcome(CleanupOutcome {
        preview_id: preview_id.to_owned(),
        deleted_files,
        freed_bytes,
        skipped_files,
        errors,
    }))
}

fn analyze_storage(root_path: Option<String>) -> Result<ServiceReply, ApiError> {
    let root = root_path
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .or_else(|| env::var_os("USERPROFILE").map(PathBuf::from))
        .unwrap_or_else(env::temp_dir);

    if is_reparse_point(&root) || !root.is_dir() {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Storage root must be an accessible directory.".to_owned(),
        });
    }
    let (total_bytes, free_bytes) = query_disk_space(&root).unwrap_or((0, 0));
    let mut entries = Vec::new();
    let mut measured_bytes = 0_u64;
    let mut hidden_count = 0_u64;
    let mut access_denied_count = 0_u64;
    let mut skipped_reparse_count = 0_u64;

    match fs::read_dir(&root) {
        Ok(read) => {
            for item in read.take(48) {
                let Ok(entry) = item else {
                    access_denied_count += 1;
                    continue;
                };
                let path = entry.path();
                if is_reparse_point(&path) {
                    skipped_reparse_count += 1;
                    continue;
                }
                let is_hidden = is_hidden_file(&path);
                if is_hidden {
                    hidden_count += 1;
                }
                let name = entry.file_name().to_string_lossy().into_owned();
                let is_dir = path.is_dir();
                let (size_bytes, item_count) = if is_dir {
                    measure_bounded_dir(&path, 3, MAX_SCAN_ENTRIES_PER_DIR)
                } else {
                    (fs::metadata(&path).map_or(0, |m| m.len()), 1)
                };
                measured_bytes = measured_bytes.saturating_add(size_bytes);
                entries.push(StorageEntry {
                    path: path.to_string_lossy().into_owned(),
                    name,
                    size_bytes,
                    is_dir,
                    item_count,
                    is_hidden,
                });
            }
        }
        Err(_) => {
            access_denied_count += 1;
        }
    }
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.size_bytes));
    entries.truncate(16);

    Ok(ServiceReply::StorageAnalysis(StorageAnalysis {
        root_path: root.to_string_lossy().into_owned(),
        total_bytes,
        free_bytes,
        measured_bytes,
        top_entries: entries,
        bounded_note: "Top-level directory sampling is bounded per folder, skips reparse links, and surfaces hidden/access-denied counts read-only.".to_owned(),
        hidden_count,
        access_denied_count,
        skipped_reparse_count,
        cancelled: false,
    }))
}

fn preview_shred(ctx: &ServiceContext, paths: &[String]) -> Result<ServiceReply, ApiError> {
    if paths.is_empty() {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Select at least one file to preview shredding.".to_owned(),
        });
    }
    let now = now_unix_seconds();
    let mut items = Vec::new();

    for raw in paths.iter().take(32) {
        let path = PathBuf::from(raw);
        let lower = raw.to_ascii_lowercase();
        if !path.is_absolute()
            || !path.is_file()
            || is_reparse_point(&path)
            || lower.starts_with(r"c:\windows")
            || lower.starts_with(r"c:\program files")
            || path.starts_with(ctx.quarantine.vault_dir())
        {
            items.push(ShredPreviewItem {
                path: raw.clone(),
                size_bytes: 0,
                media_kind: ShredMediaKind::Unknown,
                allowed: false,
                warning: "Refused: only regular non-system user files can be shredded.".to_owned(),
            });
            continue;
        }
        let size_bytes = fs::metadata(&path).map_or(0, |m| m.len());
        let media_kind = detect_media_kind(&path);
        let warning = match media_kind {
            ShredMediaKind::Hdd => {
                "Rotating HDD detected: multi-pass overwrite + flush will run before unlink."
                    .to_owned()
            }
            ShredMediaKind::Ssd | ShredMediaKind::Removable | ShredMediaKind::Unknown => {
                "SSD / flash storage uses wear leveling and TRIM: permanent erasure of remapped blocks cannot be guaranteed."
                    .to_owned()
            }
        };
        items.push(ShredPreviewItem {
            path: raw.clone(),
            size_bytes,
            media_kind,
            allowed: true,
            warning,
        });
    }

    let preview = ShredPreview {
        preview_id: format!("prev-shred-{}", Uuid::new_v4()),
        created_at_unix_seconds: now,
        items,
    };
    if let Ok(mut guard) = ctx.previews.lock() {
        guard
            .shred_previews
            .retain(|_, (ts, _)| now.saturating_sub(*ts) < PREVIEW_TTL_SECONDS);
        guard
            .shred_previews
            .insert(preview.preview_id.clone(), (now, preview.clone()));
    }
    Ok(ServiceReply::ShredPreview(preview))
}

fn execute_shred(ctx: &ServiceContext, preview_id: &str) -> Result<ServiceReply, ApiError> {
    let now = now_unix_seconds();
    let cached = {
        let mut guard = ctx.previews.lock().map_err(|_| ApiError {
            code: ApiErrorCode::Internal,
            message: "Preview lock poisoned".to_owned(),
        })?;
        guard.shred_previews.remove(preview_id)
    };
    let Some((created, preview)) = cached else {
        return Err(ApiError {
            code: ApiErrorCode::Conflict,
            message: "Shred preview expired or already executed.".to_owned(),
        });
    };
    if now.saturating_sub(created) > PREVIEW_TTL_SECONDS {
        return Err(ApiError {
            code: ApiErrorCode::Conflict,
            message: "Shred preview expired; preview files again.".to_owned(),
        });
    }

    let mut shredded_files = 0_u64;
    let mut failed_files = 0_u64;
    let mut messages = Vec::new();
    let mut total_bytes = 0_u64;

    for item in preview.items {
        if !item.allowed {
            failed_files += 1;
            messages.push(format!("{}: {}", item.path, item.warning));
            continue;
        }
        let path = PathBuf::from(&item.path);
        if !path.is_file() || is_reparse_point(&path) {
            failed_files += 1;
            messages.push(format!("{}: missing or became reparse point.", item.path));
            continue;
        }
        let passes = if item.media_kind == ShredMediaKind::Hdd {
            &[0xAA_u8, 0x55, 0x00][..]
        } else {
            &[0x00_u8][..]
        };
        match overwrite_and_delete(&path, passes) {
            Ok(len) => {
                shredded_files += 1;
                total_bytes += len;
                let suffix = if item.media_kind == ShredMediaKind::Hdd {
                    "3-pass overwrite + deleted"
                } else {
                    "single-pass overwrite + deleted (SSD wear-leveling caveat applies)"
                };
                messages.push(format!("{}: {suffix}", item.path));
            }
            Err(err) => {
                failed_files += 1;
                messages.push(format!("{}: {err}", item.path));
            }
        }
    }

    let _ = ctx.storage.record_maintenance_job(
        "shred",
        &format!("Shredded {shredded_files} file(s), failed {failed_files}."),
        total_bytes,
    );
    ctx.log_event(
        "utilities",
        "medium",
        "File shred completed",
        &format!("Processed {shredded_files} file(s); failed {failed_files}."),
    );

    Ok(ServiceReply::ShredOutcome(ShredOutcome {
        preview_id: preview_id.to_owned(),
        shredded_files,
        failed_files,
        messages,
    }))
}

fn export_activity(ctx: &ServiceContext, redact_paths: bool) -> Result<ServiceReply, ApiError> {
    let page = ctx.storage.list_events(None, 0).map_err(map_storage_err)?;
    let json = serde_json::to_string_pretty(&page.entries).map_err(|e| ApiError {
        code: ApiErrorCode::Internal,
        message: format!("Failed serializing activity export: {e}"),
    })?;
    let out = if redact_paths {
        redact_sensitive_paths(&json)
    } else {
        json
    };
    Ok(ServiceReply::ExportedText(out))
}

fn collect_cleanable_files(
    root: &Path,
    skip_prefix: &Path,
    now_sys: SystemTime,
) -> (Vec<PathBuf>, u64, u64) {
    let mut stack = vec![root.to_path_buf()];
    let mut files = Vec::new();
    let mut total_bytes = 0_u64;
    let mut skipped = 0_u64;

    while let Some(dir) = stack.pop() {
        let Ok(read) = fs::read_dir(&dir) else {
            skipped += 1;
            continue;
        };
        for entry in read.flatten() {
            if files.len() >= MAX_SCAN_ENTRIES_PER_DIR {
                return (files, total_bytes, skipped);
            }
            let path = entry.path();
            if path.starts_with(skip_prefix) || is_reparse_point(&path) {
                skipped += 1;
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else if path.is_file() {
                if let Ok(meta) = fs::metadata(&path) {
                    let recent = meta
                        .modified()
                        .ok()
                        .and_then(|m| now_sys.duration_since(m).ok())
                        .is_some_and(|age| age.as_secs() < MIN_TEMP_AGE_SECONDS);
                    if recent {
                        skipped += 1;
                        continue;
                    }
                    total_bytes += meta.len();
                    files.push(path);
                } else {
                    skipped += 1;
                }
            }
        }
    }
    (files, total_bytes, skipped)
}

fn measure_bounded_dir(root: &Path, max_depth: usize, max_items: usize) -> (u64, u64) {
    let mut stack = vec![(root.to_path_buf(), 0_usize)];
    let mut total = 0_u64;
    let mut count = 0_u64;

    while let Some((dir, depth)) = stack.pop() {
        let Ok(read) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in read.flatten() {
            if usize::try_from(count).unwrap_or(usize::MAX) >= max_items {
                return (total, count);
            }
            let path = entry.path();
            if is_reparse_point(&path) {
                continue;
            }
            if path.is_dir() {
                if depth < max_depth {
                    stack.push((path, depth + 1));
                }
            } else if let Ok(meta) = fs::metadata(&path) {
                total = total.saturating_add(meta.len());
                count += 1;
            }
        }
    }
    (total, count)
}

fn overwrite_and_delete(path: &Path, patterns: &[u8]) -> std::io::Result<u64> {
    let len = fs::metadata(path)?.len();
    {
        let mut file = OpenOptions::new().write(true).open(path)?;
        let mut buf = vec![0_u8; 64 * 1024];
        for &byte in patterns {
            buf.fill(byte);
            file.seek(SeekFrom::Start(0))?;
            let mut rem = len;
            while rem > 0 {
                let chunk = usize::try_from(rem.min(buf.len() as u64)).unwrap_or(buf.len());
                file.write_all(&buf[..chunk])?;
                rem -= chunk as u64;
            }
            file.sync_all()?;
        }
    }
    fs::remove_file(path)?;
    Ok(len)
}
