# Revision 07 toolchain inventory

Environment: Microsoft Windows 11 Pro x64, version `10.0.26300`, build `26300`. Tool versions below were observed on 2026-12-01 unless marked unavailable.

| Tool | Observed status |
|---|---|
| RTK | `0.37.2` |
| Rust / Cargo | `rustc 1.100.0`; `cargo 1.100.0` |
| Node.js / npm | `v24.11.0`; `11.6.1` |
| Git | `2.47.1.windows.2` |
| Tauri CLI | Global `cargo-tauri-cli 2.12.6`; desktop package pins `@tauri-apps/cli 2.13.0`, which ran `tauri:build` |
| ClamAV | `1.5.3`; benign runtime test passed with local signature directory |
| Playwright CLI | Present; not used for this native entry-gate review |
| Spec Kit CLI (`specify`) | Present; no new baseline specification was created |
| FigCraft CLI | Present; no UI was changed, so design tool was not invoked |
| OpenSpec CLI | Not found; existing OpenSpec change files were reviewed, not CLI-validated |
| `cargo-audit` | Not found; `cargo audit --locked` returned Cargo exit 101 (`no such command`) |
| `cargo-deny` | Not found; `cargo deny check` returned Cargo exit 101 (`no such command`) |
| `cargo-nextest` | Not found |
| `cargo-llvm-cov` | Not found |
| `tauri-driver` | Not found |
| Edge WebDriver (`msedgedriver`) | Not found |
| GitHub Actions audit tools | `cargo-audit 0.23.0` and `cargo-deny 0.22.2` were installed by CI and passed on both PR #3 runs; `npm audit --audit-level=high` also passed |

Local `cargo-audit`/`cargo-deny` invocations remain **BLOCKED** by unavailable tools, but automated dependency checks passed in CI. This does not replace an independent application security review. Native desktop automation was not run. No tools were installed globally during this review. See ignored local evidence logs under `evidence/raw-logs/`; sensitive host paths are not copied into tracked evidence.
