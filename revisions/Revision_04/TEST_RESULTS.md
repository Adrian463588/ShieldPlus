# Revision 04 test results

Execution platform: Windows 11 Pro x64, build 26300. Final code verification was run after the scanner robustness fixes. Raw logs are saved under `evidence/raw-logs/`.

| Command / evidence | Exit | Actual result | Status |
|---|---:|---|---|
| `rtk cargo fmt --all -- --check` | 0 | Workspace formatting passed. | VERIFIED |
| `rtk cargo test --workspace --locked` | 0 | 15 passed, 1 ignored. | VERIFIED |
| `rtk cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | No Clippy warnings. | VERIFIED |
| `rtk cargo test -p shieldplus-scanner --locked --test clamav_runtime -- --ignored --nocapture` | 0 | One opt-in test exercised the configured local ClamAV against benign fixtures. | VERIFIED |
| Frontend typecheck | 0 | TypeScript `tsc --noEmit` passed. | VERIFIED |
| Frontend lint | 0 | ESLint passed. | VERIFIED |
| Frontend tests | 0 | 2 test files, 6 tests passed. | VERIFIED |
| Frontend production build | 0 | Vite build passed; JS 247.78 kB (76.22 kB gzip), CSS 12.22 kB. | VERIFIED |
| `rtk cargo build --manifest-path apps/desktop/src-tauri/Cargo.toml --no-default-features` | 0 | Tauri Rust application dev build passed. | VERIFIED |
| `rtk npm --prefix apps/desktop run tauri:build` | 0 | Release desktop executable built; not an installer test. | VERIFIED |
| Native Tauri Quick Scan, configured ClamAV | — | Interactive native command returned a report: 8 scanned, 0 detected, 0 skipped, 0 errors; stale signatures and missing YARA-X caused Unknown/Partial. Text observation: `evidence/test-results/native-ui-run.md`. | VERIFIED |
| ClamAV definitions | — | Signature version 28096, built 2026-08-18, older than seven days. Database was not modified. | BLOCKED |
| Current-code end-to-end cancellation | — | Not rerun after latest scanner edits. | NOT RUN |
| SQLite migration/persistence, service pipe, FreshClam, quarantine, full/custom scan, EICAR | — | Not implemented or not run. EICAR was not used. | NOT RUN |
| Native UI automation / installer / uninstaller | — | `tauri-driver` and Edge WebDriver unavailable; installer absent. | NOT RUN |
| `cargo-audit` / `cargo-deny` | — | Tools unavailable; dependency and license audits remain open. | BLOCKED |

The report distinguishes successful build/test checks from incomplete product acceptance. A successful test suite is not a production antivirus claim.
