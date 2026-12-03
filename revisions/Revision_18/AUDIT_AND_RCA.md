# Revision 18 — Root Cause Analysis (`v0.1.0-alpha.5` Live Windows 11 Profiling)

All measurements below were captured on Windows 11 x64 against the built `v0.1.0-alpha.5` binaries (`main` @ `629fe63`) before code modifications:

1. **Quick Scan Discovery & Preparation Bottleneck (`pipeline.rs`)**
   - Default Quick Scan targets on a typical developer profile total **133,488+ files** (`%TEMP%` ~123,719 files + `Desktop` ~9,183 + `Downloads` ~412 + `Documents` ~174).
   - Polling `GetActiveScans` over the local named pipe at 1s intervals (`t=1..15s`) showed `Preparing` (`Discovering files...`) advancing at only **~300 files/second** (`filesDiscovered`: `75` @ 1s, `300` @ 2s, `650` @ 3s, `875` @ 4s, `3,250` @ 12s, `4,550` @ 15s) because `collect_candidate_paths` executed 4 separate Win32 path queries per item (`is_reparse_point`, `exists`, `is_file`, `is_dir`) and emitted progress unconditionally every 25 paths.
   - Immediately after discovery, `run_scan_pipeline` ran an un-streamed synchronous `inspect_file_identity(&path)` (`CreateFileW`) pass over all discovered paths inside `Preparing` before emitting `Running`.
2. **ClamAV Database Reload & Frozen Progress Bar (`pipeline.rs`, `clamav.rs`)**
   - Timing `C:\Program Files\ClamAV\clamscan.exe` against the host ClamAV database (`main.cvd` 89 MB + `daily.cld` 86 MB + `bytecode.cvd`) on a single file measured **`42,754 ms` (~42.8 seconds)** of silent DB loading before stdout emits the first line.
   - With `queue.chunks(500)`, scanning 133,488 files spawns `clamscan.exe` **267 times** (~3.2 hours of redundant DB loads), with 0 UI heartbeats during each 42.8s load.
   - `run_yara_phase` already pushed `scanned_files` to 100% (`total_files`) prior to ClamAV, freezing the progress bar at `100%` during the entire ClamAV phase.
   - Because any locked file in `%TEMP%` sets `ScanJobStatus::Partial` / `ScanVerdict::Unknown`, `cache_verified_clean_files` never ran, preventing Smart Cache from populating across Quick Scans; additionally it committed one SQLite transaction per file rather than batching.
3. **AI Cold-Load Latency & Service Startup Margin (`ollama.rs`, `pipe_client.rs`)**
   - Measuring local `gemma4:e2b` against `http://127.0.0.1:11434/api/chat` showed **`49,398 ms` cold load** vs **`216 ms` warm** (`13,960 ms` warm with tool schema). Background warmup (`keep_alive: "10m"`) and `150s` stream read timeout prevent cold-start timeouts.
