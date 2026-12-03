# Sprint 16 — Non-Stalling Quick Scan Discovery, ClamAV Batching & Heartbeat, Persistent Partial Smart Cache & Cold Ollama Warmup

- Identifier: `sprint-16-quickscan-responsiveness`
- Base Commit: `main` @ `629fe63` (`v0.1.0-alpha.5`)
- Target Version: `0.1.0-alpha.6`

## Problem Statement

Live Windows 11 profiling on `alpha.5` against real user directories (`133,488+` files with ClamAV `1.5.3` enabled) and cold local Ollama runtime revealed four severe remaining runtime responsiveness bottlenecks:

1. **`E18-F01` (Discovery syscall storm & pre-Running `inspect_file_identity` stall in `run_scan_pipeline`)**:
   - `collect_candidate_paths` executes 4 separate Win32 metadata queries per path (`is_reparse_point`, `exists`, `is_file`, `is_dir`) and clones progress unconditionally every 25 paths (~300 files/sec on large `%TEMP%` trees).
   - Immediately afterward, `run_scan_pipeline` iterates all discovered paths synchronously with `inspect_file_identity(&path)` (`CreateFileW`) while still inside `Preparing` before emitting `ScanJobStatus::Running`.
   - `Storage` is queried row-by-row per file during `run_yara_phase`, and clean Smart Cache entries are never persisted when a single unrelated locked `.lck` or `>64 MiB` file produces `ScanJobStatus::Partial` / `ScanVerdict::Unknown`.
2. **`E18-F02` (ClamAV 500-file chunking, silent 42.75s DB-load freezes & 100%-frozen progress bar)**:
   - On Windows with a ~175 MiB ClamAV database (`main.cvd` + `daily.cld`), each `clamscan.exe` process spends ~42.75s loading signatures silently with 0 stdout lines. Splitting 133,488 files into `chunks(500)` triggers ~267 full database reloads (>3 hours total) and emits zero progress updates during each DB load.
   - Because `run_yara_phase` advances `ScanProgress.scanned_files` to 100% (`total_files`) before `run_clamav_phase` begins, the UI progress bar stalls at `100%` for the entire ClamAV duration.
3. **`E18-F03` (Service startup cold timeout & local Ollama cold-load latency)**:
   - `start_local_session_service()` waits only `5s` before giving up on the local session named pipe during cold Defender/Windows launch.
   - Cold GPU/RAM load of local models such as `gemma4:e2b` takes ~49.4s (and larger models longer); without background warmup, `keep_alive` retention, and generous stream `read_timeout`, initial AI chat turns appear hung or time out.
4. **`E18-F04` (`v0.1.0-alpha.6` Release Bundle, Installer Verification & Traceability)**:
   - Bump workspace and bundle version to `0.1.0-alpha.6`, build signed-ready-structure NSIS installer + portable ZIP + SBOM, validate live Quick Scan / Cancel / Firewall / Ollama on Windows 11, update `README.md` and `docs/REQUIREMENTS_TRACEABILITY.md`, and complete PR/CI/Tag/Release flow.
