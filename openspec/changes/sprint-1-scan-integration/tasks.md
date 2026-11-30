# Tasks — Sprint 1 local scan integration

- [x] Add a contract test that rejects `Clean` for stale or incomplete engine coverage.
- [x] Add pinned YARA-X scanner module and benign-rule integration test.
- [x] Add absolute-path ClamAV discovery, signature freshness validation, bounded process execution, output parsing, timeout, and cancellation.
- [ ] Add versioned SQLite scan-job/result migration and repository tests.
- [x] Add typed Tauri runtime/Quick Scan/report/cancel commands and a scan progress channel. (In-process desktop IPC only; no service pipe.)
- [x] Replace Quick Scan preview with backend health, progress, result, finding, and issue states.
- [x] Run Windows ClamAV benign fixture and native Tauri Quick Scan; do not use EICAR on the development host.
- [x] Review scanner changes independently and correct reported stderr, empty-target, environment-root, and probe-timeout issues.
- [ ] Re-run current-code native cancellation and failure-path scenarios.
- [ ] Add authenticated Windows Service IPC, durable SQLite persistence, production rule generation, and verified update activation.
- [ ] Review complete threat model, dependency/license output, process resource use, installer/service operation, and acceptance evidence.
