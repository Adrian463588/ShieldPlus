use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Component, Path, PathBuf, Prefix},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use shieldplus_contracts::{
    protection::{
        AlertSeverity, BehavioralAlert, BehavioralAlertStatus, BehavioralCategory, MissedRunPolicy,
        RemovableDevice, ScanSchedule, ScheduleCadence, UsbPolicy,
    },
    scan::{ScanEngine, ScanMode, ScanRequest},
    security_intel::{CanaryState, CanaryStatus},
};
use shieldplus_windows::fs::{
    FsWatchAction, FsWatchBatch, enumerate_removable_volumes, is_reparse_point,
    run_directory_watcher,
};
use uuid::Uuid;

use crate::state::{ServiceContext, default_watch_paths, now_unix_seconds};

const DEBOUNCE_WINDOW: Duration = Duration::from_millis(400);
const BURST_WINDOW_SECS: u64 = 5;
const BURST_THRESHOLD_EVENTS: usize = 15;
const BURST_MIN_DISTINCT_FILES: usize = 6;
const MAX_WATCHED_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MISSED_WINDOW_TOLERANCE_SECS: u64 = 900;

/// Enables or disables real-time user-mode `ReadDirectoryChangesW` monitoring.
pub fn apply_monitoring_state(
    ctx: &Arc<ServiceContext>,
    enabled: bool,
    explicit_paths: Vec<PathBuf>,
) {
    if !enabled {
        ctx.set_watchers(None);
        if let Ok(mut guard) = ctx.monitor.lock() {
            guard.active = false;
            guard.watched_paths.clear();
        }
        return;
    }

    let roots = if explicit_paths.is_empty() {
        default_watch_paths()
    } else {
        explicit_paths.into_iter().filter(|p| p.is_dir()).collect()
    };

    let stop_flag = Arc::new(AtomicBool::new(false));
    let mut handles = Vec::new();
    let watched_strings: Vec<String> = roots
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();

    if let Ok(mut guard) = ctx.monitor.lock() {
        guard.active = !roots.is_empty();
        guard.watched_paths = watched_strings;
        guard.coverage_gap = roots.is_empty();
    }

    let canary_watch = ctx.storage.get_canary_state().ok().and_then(|state| {
        if state.enabled
            && state.status == CanaryStatus::ArmedAlertOnly
            && has_canary_markers(&state)
        {
            let root = PathBuf::from(state.directory.as_ref()?);
            Some((root, Some(state)))
        } else {
            None
        }
    });
    for (root, canary) in roots
        .into_iter()
        .map(|root| (root, None))
        .chain(canary_watch)
    {
        let local_ctx = Arc::clone(ctx);
        let local_stop = Arc::clone(&stop_flag);
        let handle = thread::Builder::new()
            .name("fs-watcher".to_owned())
            .spawn(move || {
                watch_single_root(&local_ctx, &root, &local_stop, canary.as_ref());
            });
        if let Ok(h) = handle {
            handles.push(h);
        } else if let Ok(mut guard) = ctx.monitor.lock() {
            guard.coverage_gap = true;
        }
    }

    ctx.set_watchers(Some((stop_flag, handles)));
}

fn watch_single_root(
    ctx: &Arc<ServiceContext>,
    root: &Path,
    stop_flag: &Arc<AtomicBool>,
    canary: Option<&CanaryState>,
) {
    let combined_stop = Arc::new(AtomicBool::new(false));
    let stopper = Arc::clone(&combined_stop);
    let local_stop = Arc::clone(stop_flag);
    let global_stop = Arc::clone(&ctx.shutdown);
    let bridge = thread::spawn(move || {
        while !stopper.load(Ordering::Relaxed)
            && !local_stop.load(Ordering::Relaxed)
            && !global_stop.load(Ordering::Relaxed)
        {
            thread::sleep(Duration::from_millis(100));
        }
        stopper.store(true, Ordering::Relaxed);
    });

    let mut recent_debounce: HashMap<String, Instant> = HashMap::new();
    let result = run_directory_watcher(root, &combined_stop, canary.is_none(), |batch| {
        if let Some(armed) = canary {
            if batch.overflowed {
                if let Ok(mut guard) = ctx.monitor.lock() {
                    guard.coverage_gap = true;
                }
                ctx.log_event(
                    "canary",
                    "medium",
                    "Canary monitoring gap",
                    "Windows reported a missed batch of folder changes.",
                );
            }
            if let Some(event) = batch
                .events
                .iter()
                .find(|event| is_canary_path(armed, &event.path))
                && record_canary_trigger(ctx, armed, &event.path)
            {
                combined_stop.store(true, Ordering::Relaxed);
            }
        } else {
            handle_watch_batch(ctx, batch, &mut recent_debounce);
        }
    });
    combined_stop.store(true, Ordering::Relaxed);
    let _ = bridge.join();

    if let Err(err) = result {
        ctx.record_error(&format!(
            "Directory watcher exited ({}): {err}",
            root.display()
        ));
        if let Ok(mut guard) = ctx.monitor.lock() {
            guard.coverage_gap = true;
        }
    }
}

fn handle_watch_batch(
    ctx: &Arc<ServiceContext>,
    batch: FsWatchBatch,
    debounce: &mut HashMap<String, Instant>,
) {
    let now = now_unix_seconds();
    let batch_len = batch.events.len() as u64;
    if let Ok(mut guard) = ctx.monitor.lock() {
        guard.queued_events += batch_len;
        guard.last_event_unix_seconds = Some(now);
        if batch.overflowed {
            guard.overflow_reconciliations += 1;
            guard.coverage_gap = true;
        }
    }

    if batch.overflowed {
        ctx.log_event(
            "monitoring",
            "medium",
            "Watch buffer overflow reconciled",
            "Event watcher buffer overflowed; scheduling targeted quick check.",
        );
    }

    let now_instant = Instant::now();
    debounce.retain(|_, ts| now_instant.duration_since(*ts) < Duration::from_secs(30));

    let vault_dir = ctx.quarantine.vault_dir();
    let defs_dir = ctx.config.data_dir.join("definitions");
    let loaded_yara = ctx.load_yara();
    let settings = ctx.storage.get_settings().unwrap_or_default();
    for ev in batch.events {
        if ev.path.starts_with(vault_dir) || ev.path.starts_with(&defs_dir) {
            continue;
        }
        let key = ev.path.to_string_lossy().to_ascii_lowercase();
        if let Some(prev) = debounce.get(&key)
            && now_instant.duration_since(*prev) < DEBOUNCE_WINDOW
        {
            continue;
        }
        debounce.insert(key.clone(), now_instant);

        if let Ok(mut guard) = ctx.monitor.lock() {
            guard.processed_events += 1;
            if settings.ransomware_monitoring_enabled
                && matches!(
                    ev.action,
                    FsWatchAction::Modified | FsWatchAction::RenamedNew | FsWatchAction::Added
                )
            {
                let ext = ev
                    .path
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                guard.recent_burst_events.push((now, key.clone(), ext));
                guard
                    .recent_burst_events
                    .retain(|(ts, _, _)| now.saturating_sub(*ts) <= BURST_WINDOW_SECS);
                if guard.recent_burst_events.len() >= BURST_THRESHOLD_EVENTS {
                    let distinct_files: HashSet<&str> = guard
                        .recent_burst_events
                        .iter()
                        .map(|(_, p, _)| p.as_str())
                        .collect();
                    if distinct_files.len() >= BURST_MIN_DISTINCT_FILES {
                        guard.recent_burst_events.clear();
                        drop(guard);
                        record_ransomware_burst_alert(ctx, &ev.path);
                    }
                }
            }
        }

        if matches!(
            ev.action,
            FsWatchAction::Added | FsWatchAction::Modified | FsWatchAction::RenamedNew
        ) && ev.path.is_file()
            && !is_reparse_point(&ev.path)
            && let Some((yara, _)) = loaded_yara.as_ref()
        {
            inspect_watched_file(ctx, yara, &ev.path, settings.auto_quarantine);
        }
    }
}

fn inspect_watched_file(
    ctx: &Arc<ServiceContext>,
    yara: &shieldplus_scanner::YaraScanner,
    path: &Path,
    auto_quarantine: bool,
) {
    let Ok(meta) = fs::metadata(path) else {
        return;
    };
    if meta.len() > MAX_WATCHED_FILE_BYTES {
        return;
    }
    let Ok(bytes) = fs::read(path) else {
        return;
    };
    let Ok(matches) = yara.scan_bytes(&bytes) else {
        return;
    };
    if matches.is_empty() {
        return;
    }
    let sig = matches[0].clone();
    let path_str = path.to_string_lossy().into_owned();

    if auto_quarantine {
        if let Ok(item) =
            ctx.quarantine
                .quarantine_file(&ctx.storage, path, ScanEngine::YaraX, &sig)
        {
            ctx.log_event(
                "quarantine",
                "high",
                "Real-time watcher quarantined suspicious file",
                &format!("Isolated {} ({})", item.original_path, sig),
            );
            ctx.push_notification(
                "high",
                "Suspicious file quarantined",
                &format!("Real-time monitoring isolated {path_str} matching {sig}."),
                "/scan",
            );
        }
    } else {
        let _ = ctx.storage.record_behavioral_alert(&BehavioralAlert {
            id: format!("alert-{}", Uuid::new_v4()),
            category: BehavioralCategory::PersistenceChange,
            severity: AlertSeverity::High,
            confidence_percent: 85,
            process_name: "Filesystem watcher".to_owned(),
            process_id: None,
            target_path: Some(path_str.clone()),
            evidence: format!("YARA-X rule match on file write: {sig}"),
            heuristic_note: "Detected post-write via user-mode ReadDirectoryChangesW; quarantine requires approval unless auto-quarantine is enabled.".to_owned(),
            created_at_unix_seconds: now_unix_seconds(),
            status: BehavioralAlertStatus::Open,
        });
        ctx.push_notification(
            "high",
            "Suspicious file detected",
            &format!("File watcher flagged {path_str} matching {sig}."),
            "/protection",
        );
    }
    let _ = ctx.storage.record_correlated_finding(
        &path_str,
        None,
        "yaraX",
        &sig,
        "high",
        now_unix_seconds(),
    );
}

pub(crate) fn is_local_disk_path(path: &Path) -> bool {
    let mut parts = path.components();
    matches!(parts.next(), Some(Component::Prefix(prefix))
        if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
        && parts.next() == Some(Component::RootDir)
        && parts.clone().next().is_some()
        && parts.all(|part| matches!(part, Component::Normal(name) if !name.to_string_lossy().contains([':', '\0'])))
}

pub(crate) fn has_canary_markers(canary: &CanaryState) -> bool {
    let Some(root) = canary.directory.as_deref().map(Path::new) else {
        return false;
    };
    is_local_disk_path(root)
        && !root.ancestors().any(is_reparse_point)
        && !canary.canary_files.is_empty()
        && canary.canary_files.iter().all(|item| {
            let path = Path::new(item);
            path.parent() == Some(root) && !is_reparse_point(path) && path.is_file()
        })
}

fn is_canary_path(canary: &CanaryState, path: &Path) -> bool {
    let path = path.to_string_lossy();
    canary
        .canary_files
        .iter()
        .any(|item| path.eq_ignore_ascii_case(item))
}

fn record_canary_trigger(ctx: &Arc<ServiceContext>, armed: &CanaryState, path: &Path) -> bool {
    let now = now_unix_seconds();
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let detail = format!("Windows reported a change to the marker {name}.");
    match ctx.storage.record_canary_change(armed, now, &detail) {
        Ok(true) => {}
        Ok(false) => return false,
        Err(error) => {
            ctx.record_error(&format!("Failed to record canary alert: {error}"));
            return false;
        }
    }
    let _ = ctx.storage.record_correlated_finding(
        &path.to_string_lossy(),
        None,
        "canaryDecoy",
        "Canary marker changed",
        "high",
        now,
    );
    ctx.push_notification("high", "Canary marker changed", &detail, "/protection");
    ctx.log_event("canary", "high", "Canary marker changed", &detail);
    true
}

fn record_ransomware_burst_alert(ctx: &Arc<ServiceContext>, last_path: &Path) {
    let path_str = last_path.to_string_lossy().into_owned();
    let alert = BehavioralAlert {
        id: format!("alert-{}", Uuid::new_v4()),
        category: BehavioralCategory::RansomwareBurst,
        severity: AlertSeverity::High,
        confidence_percent: 78,
        process_name: "User-mode burst detector".to_owned(),
        process_id: None,
        target_path: Some(path_str.clone()),
        evidence: format!(
            "Observed >= {BURST_THRESHOLD_EVENTS} rapid modifications/renames across >= {BURST_MIN_DISTINCT_FILES} files within {BURST_WINDOW_SECS}s near {path_str}"
        ),
        heuristic_note: "Behavioral heuristic signal only; user-mode monitoring cannot block processes pre-execution.".to_owned(),
        created_at_unix_seconds: now_unix_seconds(),
        status: BehavioralAlertStatus::Open,
    };
    let _ = ctx.storage.record_behavioral_alert(&alert);
    ctx.push_notification(
        "high",
        "Rapid file modification burst detected",
        "Multiple files were rapidly modified or renamed. Review affected location immediately.",
        "/protection",
    );
    ctx.log_event(
        "behavioral",
        "high",
        "Rapid file modification burst",
        &alert.evidence,
    );
}

/// Spawns persistent USB device and scan-schedule loops in background threads.
#[must_use]
pub fn spawn_background_loops(ctx: &Arc<ServiceContext>) -> Vec<JoinHandle<()>> {
    let mut handles = Vec::new();

    let usb_ctx = Arc::clone(ctx);
    if let Ok(h) = thread::Builder::new()
        .name("usb-monitor".to_owned())
        .spawn(move || usb_monitor_loop(&usb_ctx))
    {
        handles.push(h);
    }

    let sched_ctx = Arc::clone(ctx);
    if let Ok(h) = thread::Builder::new()
        .name("scan-scheduler".to_owned())
        .spawn(move || scheduler_loop(&sched_ctx))
    {
        handles.push(h);
    }

    handles
}

fn usb_monitor_loop(ctx: &Arc<ServiceContext>) {
    let mut seen_mounts: HashSet<String> = enumerate_removable_volumes()
        .into_iter()
        .map(|d| d.mount_point.to_ascii_lowercase())
        .collect();

    while !ctx.shutdown.load(Ordering::Relaxed) {
        sleep_interruptible(&ctx.shutdown, Duration::from_secs(2));
        if ctx.shutdown.load(Ordering::Relaxed) {
            break;
        }
        let current = enumerate_removable_volumes();
        let current_mounts: HashSet<String> = current
            .iter()
            .map(|d| d.mount_point.to_ascii_lowercase())
            .collect();
        let policy = ctx
            .storage
            .get_settings()
            .map_or(UsbPolicy::Ask, |s| s.usb_policy);

        for dev in &current {
            let key = dev.mount_point.to_ascii_lowercase();
            if seen_mounts.insert(key) {
                handle_usb_arrival(ctx, dev, policy);
            }
        }
        seen_mounts.retain(|m| current_mounts.contains(m));
    }
}

fn handle_usb_arrival(ctx: &Arc<ServiceContext>, dev: &RemovableDevice, policy: UsbPolicy) {
    ctx.log_event(
        "usb",
        "info",
        "Removable storage connected",
        &format!(
            "Detected removable volume {} ({})",
            dev.mount_point, dev.label
        ),
    );
    match policy {
        UsbPolicy::AutoScan => {
            let _ = ctx.start_background_scan(ScanRequest {
                mode: ScanMode::Removable,
                targets: vec![dev.mount_point.clone()],
                use_smart_cache: false,
            });
        }
        UsbPolicy::Ask => {
            ctx.push_notification(
                "medium",
                "Removable drive detected",
                &format!(
                    "Drive {} ({}) connected. Review or scan now.",
                    dev.label, dev.mount_point
                ),
                "/protection",
            );
        }
        UsbPolicy::Manual => {}
    }
}

fn scheduler_loop(ctx: &Arc<ServiceContext>) {
    while !ctx.shutdown.load(Ordering::Relaxed) {
        evaluate_due_schedules(ctx, now_unix_seconds());
        sleep_interruptible(&ctx.shutdown, Duration::from_secs(15));
    }
}

/// Evaluates enabled schedules deterministically against `now` using idempotent occurrence claiming.
pub fn evaluate_due_schedules(ctx: &Arc<ServiceContext>, now: u64) {
    let Ok(schedules) = ctx.storage.list_schedules() else {
        return;
    };
    for sched in schedules {
        if !sched.enabled || sched.next_run_unix_seconds == 0 || now < sched.next_run_unix_seconds {
            continue;
        }
        let occ_key = format!("{}:{}", sched.id, sched.next_run_unix_seconds);
        let new_next = compute_next_run_utc(&sched, now);
        let Ok(claimed) = ctx
            .storage
            .claim_schedule_occurrence(&sched.id, &occ_key, new_next, now)
        else {
            continue;
        };
        if !claimed {
            continue;
        }
        let missed = now.saturating_sub(sched.next_run_unix_seconds) > MISSED_WINDOW_TOLERANCE_SECS;
        if missed && sched.missed_run_policy == MissedRunPolicy::SkipUntilNext {
            ctx.log_event(
                "schedule",
                "info",
                "Missed scheduled scan skipped",
                &format!("Skipped missed window for {}", sched.name),
            );
            continue;
        }
        let req = ScanRequest {
            mode: ScanMode::Scheduled,
            targets: sched.targets.clone(),
            use_smart_cache: sched.mode == ScanMode::Smart,
        };
        let _ = ctx.start_background_scan(req);
    }
}

/// Computes the next UTC Unix timestamp for a recurring scan schedule.
#[must_use]
pub fn compute_next_run_utc(sched: &ScanSchedule, now: u64) -> u64 {
    let step = match sched.cadence {
        ScheduleCadence::Daily => 86_400_u64,
        ScheduleCadence::Weekly => 7 * 86_400_u64,
        ScheduleCadence::IntervalHours => {
            u64::from(sched.interval_hours.unwrap_or(24).max(1)) * 3600
        }
    };
    let mut candidate = if sched.next_run_unix_seconds > 0 {
        sched.next_run_unix_seconds + step
    } else {
        now + step
    };
    while candidate <= now {
        candidate = candidate.saturating_add(step);
    }
    candidate
}

fn sleep_interruptible(flag: &AtomicBool, total: Duration) {
    let mut elapsed = Duration::ZERO;
    let slice = Duration::from_millis(200);
    while elapsed < total && !flag.load(Ordering::Relaxed) {
        thread::sleep(slice);
        elapsed += slice;
    }
}
