# Revision 15 — Runtime Resource & Latency Report (`0.1.0-alpha.3`)

Measured directly from the compiled release binary `shieldplus-service.exe` (`29,145,600` bytes) during live portable smoke testing (`revisions/Revision_15/evidence/native-runtime-metrics.txt`) on Windows 11 x64 (`NT 10.0.26300.0`).

| Metric | Observed Value | Budget / Reference | Status |
|---|---:|---|---|
| Service idle working set RSS | `21.23 MiB` | Low idle footprint | PASS |
| Service peak RSS during 2 concurrent YARA-X + ClamAV scans | `31.71 MiB` | Bounded in-service host RSS (`clamscan.exe` isolated as child worker) | PASS |
| `GetRuntimeStatus` latency (warm pipe + DB + ClamAV probe) | `183 ms` | < 500 ms | PASS |
| `ListScanDrives` latency (`C:\`, `D:\`, `E:\`) | `2 ms` | < 100 ms | PASS |
| `CheckUpdates` latency (live WinHTTP GitHub Releases + FreshClam check) | `609 ms` | Interactive network responsiveness | PASS |
| Dual `StartScan` dispatch latency (2 concurrent non-blocking requests) | `2 ms` | Non-blocking immediate queue (`BUG-001`) | PASS |
| Dual custom scan end-to-end completion (2 x 8 files w/ real `clamscan.exe` + DB load) | `13,074 ms` | Full DB verification without UI stall (`BUG-002` / `BUG-003`) | PASS |
| NSIS setup installer binary size | `10,002,730 bytes` (`9.54 MiB`) | Compact standalone installer | PASS |
| Portable x64 zip bundle size | `14,346,700 bytes` (`13.68 MiB`) | Self-contained portable distribution | PASS |

## Key Engineering Efficiency Fix (`Sprint 13`)

- **Eliminated double file read during scanning**: `crates/shieldplus-scanner/src/pipeline.rs` previously computed SHA-256 hashes over candidate files before reporting progress, then re-read files during YARA-X scanning. Single-pass YARA-X + hash calculation removes silent pre-scan stalls and reports continuous `Preparing` -> `Running` progress counters (`files_discovered`, `files_analyzed`).
- **Non-blocking scan dispatch & 450 ms UI reconciliation**: Moving `StartScan` execution strictly off the request-handler wait path reduces dispatch latency to ~2 ms and prevents Tauri IPC blocking when starting 1–3 concurrent scans.
