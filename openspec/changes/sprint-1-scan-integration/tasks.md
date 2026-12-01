# Tasks — Sprint 1 local scan integration

- [x] Add a contract test that rejects `Clean` for stale or incomplete engine coverage.
- [x] Add pinned YARA-X scanner module and benign-rule integration test.
- [x] Add absolute-path ClamAV discovery, signature freshness validation, bounded process execution, output parsing, timeout, and cancellation.
- [x] Add versioned SQLite scan-job/result/detection migration and repository tests for the interim unprivileged desktop Quick Scan slice; service ownership remains open.
- [x] Add typed Tauri runtime/Quick Scan/report/cancel commands and a scan progress channel. (In-process desktop IPC only; no service pipe.)
- [x] Replace Quick Scan preview with backend health, progress, result, finding, and issue states.
- [x] Expose bounded newest-first persisted Quick Scan history pages and saved report lookup through typed Tauri commands.
- [x] Connect Activity History to actual local scan records with loading, empty, error, detail, and browser-preview states; keep runtime health independent from history read failures.
- [x] Run Windows ClamAV benign fixture and native Tauri Quick Scan; do not use EICAR on the development host.
- [x] Review scanner changes independently and correct reported stderr, empty-target, environment-root, and probe-timeout issues.
- [x] Re-run live ClamAV adapter cancellation, missing-target and file-size-limit checks on Windows ([Revision 11](../../../revisions/Revision_11/TEST_RESULTS.md)).
- [ ] Re-run cancellation and failure paths through the native desktop and verify service recovery once implemented.
- [ ] Add authenticated Windows Service IPC, service-owned durable SQLite persistence, production rule generation, and verified update activation.
- [ ] Review complete threat model, dependency/license output, process resource use, installer/service operation, and acceptance evidence.
