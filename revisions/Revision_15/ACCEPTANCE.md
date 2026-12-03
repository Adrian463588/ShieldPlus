# Revision 15 — Sprint 13 Acceptance Matrix (`v0.1.0-alpha.3`)

Status vocabulary follows `AGENTS.md` §8: `VERIFIED`, `FAILED`, `BLOCKED`, `NOT RUN`.

| ID | Feature / Bug Fix | Verification Evidence | Status |
|---|---|---|---|
| `E15-F01` | Non-blocking concurrent multi-scan queue (`BUG-001`, `BUG-003`) — bounded up to 3 jobs, per-job Pause/Resume/Cancel, SQLite persistence | `service_integration` (`sprint13_concurrent_multi_scan_auto_quarantine_drives_and_updates_work`), `native-runtime-metrics.txt` (`MaxConcurrentActiveScansObserved: 2`, `2 ms` dispatch) | **VERIFIED** |
| `E15-F02` | Real-time `Preparing` -> `Running` progress, single-pass hashing, drive selector, auto-quarantine counts (`BUG-002`, `BUG-004`) | `scanner_pipeline_tests` (`sprint13_streaming_pipeline_emits_preparing_and_running_progress_without_stall`), `service_integration`, `windows_adapters`, `native-runtime-metrics.txt`, Playwright screenshots | **VERIFIED** |
| `E15-F03` | 5-channel Update Center (WinHTTP OS-TLS GitHub Releases check, FreshClam/ClamAV discovery + version delta, verified `.exe` handoff, readable channel labels) (`BUG-005`, `BUG-006`) | `scanner_pipeline_tests` (`sprint13_update_center_tracks_all_five_channels_and_compares_semver`), `windows_adapters`, `shieldplus-desktop` (`validates_staged_installer_paths_strictly`), live `CheckUpdates` (`609 ms` real GitHub query) | **VERIFIED** |
| `E15-F04` | Cleanup Analyzer -> Category Selection -> Confirmed `<dialog>` Execution -> Results (`BUG-007`) | `service_integration` (`cleanup_preview_authorizes_only_unchanged_files_and_cannot_be_replayed`), Playwright QA (`utilities-cleanup-1366.png`) | **VERIFIED** |
| `E15-F05` | Clean Crayon v2 UX polish, responsive layouts, Light/Dark & EN/ID parity, accessible states (`BUG-008`) | `apps/desktop` Vitest (`7 passed`), `typecheck`, `lint`, Playwright QA (`1024x640`, `1366x768`, `1920x1080`, 0 errors) | **VERIFIED** |
| `E15-F06` | Regression suite, `Revision_15` evidence, top-of-README downloads, NSIS `.exe` + portable `.zip` `0.1.0-alpha.3` (`BUG-009`, `BUG-010`) | `cargo test --workspace --locked` (**53 passed, 5 ignored**), `scripts/build-release.ps1`, `SHA256SUMS.txt`, `sbom-spdx.json` (`672` packages) | **VERIFIED (Local)** |
| `E14-F05` | Production EV Authenticode code signing of release installers/binaries | No EV hardware token or signing certificate configured | **BLOCKED** |

## Scope Boundaries Observed

- Microsoft Defender, UAC, Secure Boot, HVCI, and Windows Firewall were never disabled or weakened.
- Browser verification via Playwright proves UI state/accessibility on `dist/` and complements—rather than replaces—Windows service integration tests (`service_integration`, `windows_adapters`, and live portable `shieldplus-service.exe` smoke telemetry).
- Release installers built in `0.1.0-alpha.3` remain unsigned pre-release alpha artifacts and must be documented truthfully as unsigned.
