# Raw Log Index

All timestamps are UTC from the evidence file creation time. Logs preserve command output and an EXIT_CODE marker. The feature/test prefix uses the repository's evidence naming convention.

| Test | Log |
|---|---|
| Rust format check | FND-06_TC-CARGO-FMT_20261130T203236Z.log |
| Rust workspace tests | FND-06_TC-CARGO-TEST_20261130T203237Z.log |
| Clippy with warnings denied | FND-06_TC-CARGO-CLIPPY_20261130T203241Z.log |
| Tauri debug build | FND-06_TC-TAURI-DEBUG-BUILD_20261130T203244Z.log |
| Tauri release build | FND-06_TC-TAURI-RELEASE-BUILD_20261130T203246Z.log |
| Frontend lint | FND-06_TC-FRONTEND-LINT_20261130T203358Z.log |
| Frontend typecheck | FND-06_TC-FRONTEND-TYPECHECK_20261130T203355Z.log |
| Frontend tests | FND-06_TC-FRONTEND-TEST_20261130T203403Z.log |
| Frontend production build | FND-06_TC-FRONTEND-PROD-BUILD_20261130T203405Z.log |
| Spec Kit CLI readiness | FND-06_TC-SPECKIT-CLI-CHECK_20261130T204933Z.log |

The OpenSpec CLI, cargo-audit, cargo-deny, tauri-driver, and Edge WebDriver were not available; no log claims to run those tools.
