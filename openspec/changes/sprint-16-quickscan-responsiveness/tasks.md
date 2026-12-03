# Tasks — Sprint 16 (`sprint-16-quickscan-responsiveness`)

- [x] **T1 — Empirical RCA on Windows 11 host (`alpha.5` @ `629fe63`)**
  - Measured `collect_candidate_paths` throughput (~300 files/sec, 4,550 files in 15s) across 133,488+ user Quick Scan files.
  - Measured `C:\Program Files\ClamAV\clamscan.exe --database=D:\Antivirus\database` single DB load time: `42,754 ms`.
  - Measured local Ollama `gemma4:e2b` cold load latency (`49,398 ms`), warm (`216 ms`), and warm with tools (`13,960 ms`).
- [x] **T2 — RED TDD tests (`E18-F01`, `E18-F02`, `E18-F03`)**
  - Storage bulk cache load/save transaction tests in `crates/shieldplus-storage`.
  - Pipeline tests verifying zero post-discovery `Preparing` stall, partial-verdict verified-clean caching across runs, dual-engine progress scaling without stalling at 100%, and `CLAMAV_BATCH_SIZE >= 5_000`.
  - ClamAV silent-load heartbeat test & Ollama warmup loopback SSRF/keep-alive tests.
- [x] **T3 — GREEN minimal surgical implementation**
  - `crates/shieldplus-storage/src/lib.rs`: add `load_clean_smart_cache_map` and transactional `upsert_smart_cache_batch`.
  - `crates/shieldplus-scanner/src/clamav.rs`: add 500ms silent-load keepalive heartbeat in `run_scan_process` while preserving counters and instant cancellation.
  - `crates/shieldplus-scanner/src/pipeline.rs`: single-pass `DirEntry` traversal, move `inspect_file_identity` into streaming `run_yara_phase`, raise batch size to `15_000`, weight dual-engine progress cleanly, track per-file clean verification even on `Partial` scans, and flush via `upsert_smart_cache_batch`.
  - `apps/desktop/src-tauri/src/{pipe_client.rs, ollama.rs, backend.rs}` + `apps/desktop/src/{api.ts, components/AssistantDock.tsx, views/ScanView.tsx}`: `10s` pipe startup wait, `keep_alive: "10m"`, `150s` chat read timeout, non-blocking model warmup on drawer open, and live discovery counter polish.
- [x] **T4 — KEEP, version bump `0.1.0-alpha.6`, live Windows 11 validation, release build & GitHub publish**
