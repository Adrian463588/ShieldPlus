# Test results

Environment: Windows 11 Pro x64, version `10.0.26300.9974`; Rust/Cargo `1.100.0`; Node `v24.11.0`; npm `11.6.1`. Source changes are on `codex/sprint-1-durable-scan-history`.

| Command / check | Status | Result |
|---|---|---|
| `rtk cargo fmt --all -- --check` | VERIFIED, exit 0 | Formatting check passed. |
| `rtk cargo test -p shieldplus-desktop scan_history::tests --locked` | VERIFIED, exit 0 | 5 focused persistence tests passed. The concurrent first-open case first reproduced `table scan_job already exists`; it passed after migration recheck was added. |
| `rtk cargo clippy --workspace --all-targets --locked -- -D warnings` | VERIFIED, exit 0 | No Clippy issues. |
| `rtk cargo test --workspace --locked` | VERIFIED, exit 0 | 21 passed, 1 ignored; optional ClamAV runtime test ignored by default. |
| `rtk npm --prefix apps/desktop ci` | VERIFIED, exit 0 | 216 packages added; audit summary reported 0 vulnerabilities. |
| `rtk npm --prefix apps/desktop run typecheck` | VERIFIED, exit 0 | TypeScript check passed. |
| `rtk npm --prefix apps/desktop run lint` | VERIFIED, exit 0 | ESLint passed. |
| `rtk npm --prefix apps/desktop run test` | VERIFIED, exit 0 | 2 files / 6 frontend tests passed; IPC is mocked. |
| `rtk npm --prefix apps/desktop run build` | VERIFIED, exit 0 | Vite production bundle built. |
| `rtk npm --prefix apps/desktop run tauri:build` | VERIFIED, exit 0 | Tauri release executable built with `--no-bundle`; no installer was created. |
| Revision 08 Markdown links | VERIFIED, exit 0 | 20 Markdown files checked; no missing local links. |
| `rtk git diff --check` | VERIFIED, exit 0 | No whitespace errors in the worktree diff. |
| ClamAV benign runtime fixture | NOT RUN | `C:\Program Files\ClamAV\clamscan.exe` and `D:\Antivirus\database` are absent in this environment; no test was completed. |
| `cargo audit --version`, `cargo deny --version` | BLOCKED | Both Cargo subcommands are unavailable. No vulnerability or license conclusion. |
| Native Tauri UI/service/installer, service lifecycle, security tests, performance benchmark | NOT RUN | No evidence captured for this slice. |

The initial frontend commands failed to start before `npm ci` because `node_modules` was absent; after `npm ci`, all four frontend checks above passed. The runtime ClamAV test was not run because its required local executable and database were missing.

No screenshot is included: no UI was launched for native visual inspection, and the layout did not change.
