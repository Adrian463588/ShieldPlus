# Delta Specification: Quick Scan Responsiveness, ClamAV Heartbeat & AI Cold-Load Reliability (`sprint-16-quickscan-responsiveness`)

## ADDED Requirements

### Requirement: Single-Pass Discovery and Non-Blocking Preparation (`E18-F01`)
`run_scan_pipeline` SHALL discover candidate paths using directory entry metadata (`file_type` / cached Win32 file attributes) without redundant per-file `exists`/`is_file`/`is_dir` stat storms, throttle discovery progress callbacks by wall-clock cadence, transition to `ScanJobStatus::Running` immediately after path discovery without pre-opening every file inside `Preparing`, preload matching `SmartCache` records in one bulk SQLite query per generation key, and persist verified-clean files in a single SQLite transaction even when unrelated locked or oversized files cause the overall `ScanReport` status to finish as `Partial` with fail-closed `ScanVerdict::Unknown`.

#### Scenario: Discovery and YARA streaming exclude no valid targets and enter Running immediately
- **WHEN** `run_scan_pipeline` scans a directory containing readable clean files and a `>64 MiB` skipped file (or inaccessible file) with `use_smart_cache = true`
- **THEN** zero `Preparing` progress events appear after `"Discovery complete"`, `Running` progress advances incrementally from file #1, the final `ScanReport` preserves `ScanVerdict::Unknown` / `ScanJobStatus::Partial` fail-closed accuracy, and a subsequent scan under the same `generation_key` records `cached_files > 0` for the verified clean files.

### Requirement: Large-Batch ClamAV Execution, Load Heartbeat, and Two-Phase Progress (`E18-F02`)
`run_clamav_phase` SHALL batch `--file-list` invocations at `15,000` paths per process invocation (instead of `500`), emit non-inflating `ScanProgress` heartbeats with elapsed loading detail during silent ClamAV database initialization so cancellation and elapsed timers remain responsive, and weight dual-engine `ScanProgress.scanned_files` across both `YARA-X` and `ClamAV` while preserving exact unique counts in `ScanReport.scanned_files`.

#### Scenario: ClamAV progress heartbeat fires during silent signature database loading
- **WHEN** a `ClamAvScanner` child process runs without stdout output longer than the heartbeat interval before exiting cleanly or detecting a finding
- **THEN** `run_scan_process` emits periodic heartbeat callbacks without corrupting `scanned_files` counters and `run_clamav_phase` reports `"Loading ClamAV signature database..."` while preserving immediate `<200ms` cancellation responsiveness.

### Requirement: Cold Service Connect Resilience & Local AI Warmup (`E18-F03`)
`start_local_session_service()` SHALL allow up to `10s` for cold pipe readiness, and `ollama.rs` SHALL pass `"keep_alive": "10m"`, allow `150s` read timeout on chat streams, and expose an asynchronous best-effort `assistant_warm_ollama_model` command so cold GPU/RAM model loading does not block the user's first chat request.

#### Scenario: Cold warmup payload targets loopback Ollama cleanly
- **WHEN** `warm_ollama_model_at` is invoked with a non-loopback endpoint or invalid URL
- **THEN** it rejects the request with `ApiErrorCode::InvalidInput` before network I/O, and for loopback endpoints sends a non-generating keep-alive request without disrupting chat execution.
