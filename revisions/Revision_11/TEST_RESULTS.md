# Revision 11 verification

Local runs used Windows 11 Pro x64 build 26300. Evidence below identifies what each scenario proves. Baseline source is `24b4a2e` plus the installer and scanner changes recorded in this revision.

| Scenario or command | Status | Observed result |
|---|---|---|
| Sprint PRD ID comparison with canonical RTM | VERIFIED | Exit 0. Eight PRDs, 42 unique IDs, exact agreement with the canonical product IDs. |
| FigCraft `info revisions/Revision_03/wireframes/ShieldPlus_Sprint_0.figcraft` | VERIFIED | Exit 0. Editable source opened with 29 top-level frames. |
| Playwright at 1024×640 | VERIFIED | Browser preview badge visible, no document overflow, Enter opened Quick Scan, Settings opened, and Dark theme persisted on reload. DPI and native tray were outside this browser run. |
| `npm ci`, `npm run typecheck`, `npm run lint`, `npm run test` and Vite production build | VERIFIED | Exit 0 for each. 217 packages audited, no npm vulnerabilities reported, 8 frontend tests passed. |
| `npm --prefix apps/desktop run tauri:foundation` | VERIFIED | Exit 0. Tauri generated the x64 NSIS installer after validating its NSIS tool downloads. The local bundle was built from the foundation worktree before the scanner commit was integrated. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | VERIFIED | Exit 0 on the scanner branch. |
| ClamAV parser and exit-status regressions | VERIFIED | Three targeted tests failed on the original behavior. The updated scanner suite passed 11 unit tests plus the deterministic YARA-X fixture. |
| `cargo test -p shieldplus-scanner --test clamav_runtime --locked -- --ignored --nocapture --test-threads=1` | VERIFIED | Exit 0. Four real ClamAV tests passed. [Runtime transcript](evidence/test-results/clamav-runtime.txt) |
| Windows desktop Quick Scan and SQLite | VERIFIED (baseline) | [Revision 10](../Revision_10/TEST_RESULTS.md) shows actual UI counters and a matching partial SQLite row. The new runtime tests exercised the scanner adapter. |
| Native onboarding, DPI, tray, service, and physical USB | NOT RUN | A Windows 11 guest or dedicated lab with those capabilities is needed for the respective scenarios. |

The size-limit test creates a temporary zero-filled 110 MiB file. The cancellation test sets the cancellation flag 200 ms into a live scan. The missing-target scenario includes a real benign file and a path beneath that file that cannot exist. It confirms one processed file and one error. No detection-efficacy test was run.

Local foundation bundle: `ShieldPlus Foundation_0.1.0-alpha.1_x64-setup.exe`, 5,137,633 bytes, SHA-256 `1a4d53bda4d26d642b9d4b7d99cd2b99ddebb34c47b2a820ca63aac8e6578b01`. CI builds a separate bundle and checks silent installation and removal on a hosted Windows runner.
