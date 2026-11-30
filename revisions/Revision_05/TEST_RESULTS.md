# Test Results

All commands were executed on Windows 11 Pro, build 26300, on 2026-12-01. Full output and actual exit markers are in evidence/raw-logs.

| Check | Result | Evidence |
|---|---|---|
| Rust formatting | VERIFIED, exit 0 | raw-logs/FND-06_TC-CARGO-FMT_20261130T203236Z.log |
| Rust workspace unit/integration tests | VERIFIED for the present code, exit 0; 15 passed, 1 ignored | raw-logs/FND-06_TC-CARGO-TEST_20261130T203237Z.log |
| Clippy all targets, warnings denied | VERIFIED for present code, exit 0 | raw-logs/FND-06_TC-CARGO-CLIPPY_20261130T203241Z.log |
| Tauri development build | VERIFIED, exit 0 | raw-logs/FND-06_TC-TAURI-DEBUG-BUILD_20261130T203244Z.log |
| Tauri release build | VERIFIED, exit 0 | raw-logs/FND-06_TC-TAURI-RELEASE-BUILD_20261130T203246Z.log |
| Frontend typecheck | VERIFIED, exit 0 | raw-logs/FND-06_TC-FRONTEND-TYPECHECK_20261130T203355Z.log |
| Frontend lint | VERIFIED, exit 0 | raw-logs/FND-06_TC-FRONTEND-LINT_20261130T203358Z.log |
| Frontend tests | VERIFIED, 6 passed, exit 0 | raw-logs/FND-06_TC-FRONTEND-TEST_20261130T203403Z.log |
| Frontend production build | VERIFIED, exit 0 | raw-logs/FND-06_TC-FRONTEND-PROD-BUILD_20261130T203405Z.log |
| Spec Kit CLI readiness check | VERIFIED, exit 0; CLI reports ready | raw-logs/FND-06_TC-SPECKIT-CLI-CHECK_20261130T204933Z.log |
| ClamAV runtime fixture test | NOT RUN; ignored test requires explicit executable and database environment variables, which were absent. Signature freshness was not re-probed. | crates/shieldplus-scanner/tests/clamav_runtime.rs; no runtime log |
| Native service/IPC, filesystem monitor, USB, schedule, persistence, quarantine | NOT RUN; implementation absent | See SPRINT_1_REGRESSION_AUDIT.md |
| Native UI automation, installer/uninstaller | NOT RUN; driver and installer unavailable | TOOLCHAIN.md |
| cargo-audit, cargo-deny, performance load suite | NOT RUN; tools/features unavailable | TOOLCHAIN.md; PERFORMANCE_REPORT.md |

The YARA-X test covers one benign deterministic test rule; it does not establish production rule coverage.
