# Sprint 13 Design Decisions

## Workstream A — Streaming & Multi-Job Scan Pipeline
- **Eliminate silent pre-hash stall**: Emit `ScanJobStatus::Preparing` (`files_discovered`, `current_path`) throttled during directory traversal. Move metadata + hashing inline with file inspection and hash `YARA-X` read buffers in memory (`sha256_bytes_hex`), halving disk reads and streaming real `Running` progress immediately.
- **Honest Progress**: Remove hardcoded `35%` in `ScanView.tsx`. When `totalFiles` is `None` or `0`, display indeterminate progress + `"Discovering files..."`; compute percentage strictly as `Math.min(100, Math.round((scannedFiles / totalFiles) * 100))`, real elapsed time, and ETA only once `scannedFiles > 0 && totalFiles > scannedFiles`.
- **Bounded Concurrent Job Registry**: Replace `active_scan: Option<ActiveScanHandle>` with `scan_jobs: Mutex<Vec<ActiveScanHandle>>` (`MAX_ACTIVE_WORKERS = 2`, duplicate request check, explicit queued reason when workers busy, per-job `Pause`/`Resume`/`Cancel`). Update `ScanReport.quarantined_files` & `failed_quarantines` before persisting to SQLite.
- **Drive Selector & Native Pickers**: Expose `ListScanDrives` over IPC and Win32 `IFileOpenDialog` (`pick_scan_targets`, `pick_offline_bundle`) in `shieldplus-windows` / Tauri backend.

## Workstream B — Unified 5-Channel Update Center (`WinHttp` TLS)
- Use `Win32_Networking_WinHttp` (`shieldplus-windows/src/http.rs`) constrained strictly to approved GitHub/HTTPS hosts (`api.github.com`, `github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`) with OS SChannel TLS validation (zero new TLS crate trees).
- Check all 5 channels independently (`Application`, `ClamAvEngine`, `ClamAv`, `YaraRules`, `ThreatFeed`), persist check timestamps/states in SQLite v4 (`update_channel_state`), verify SHA-256 / ECDSA P-256 before staging, run `freshclam` cleanly into managed definitions (discovering `freshclam.conf` / `PATH` / `Program Files\ClamAV`), and present `"You're up to date"` / `"Update available"` / `"Offline"` truthfully.

## Workstream C & D — Unified Cleanup & Clean Crayon v2 Refinement
- Unify `Temporary files`, `Browser cache`, `Crash reports`, and `Recycle Bin` into one clean category checklist with `Analyze` -> `Clean <size>` -> accessible `<dialog>` confirmation -> progress -> results (`Cleanup completed` / `Cleanup completed with warnings` + `Analyze again`), keeping handle-bound TOCTOU verification (`CleanupFileIdentity`) underneath.
- Preserve Clean Crayon v2 tokens (`#F7F5EF`, `#FFFFFF`, `#151B23` dark, `#2359B0`), `>=44px` hit targets, `prefers-reduced-motion`, and EN/ID localization while removing raw enum names (`threatFeed`, `yaraRules`).
