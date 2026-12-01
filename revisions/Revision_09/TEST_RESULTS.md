# Test results

Environment: Windows desktop host; OS edition/build, Rust version, Node version, and npm version were not captured. Commands ran from the feature worktree.

| Command / check | Result | Actual output |
|---|---|---|
| `rtk cargo fmt --all -- --check` | VERIFIED, exit 0 | No formatting differences. |
| `rtk cargo clippy --workspace --all-targets --locked -- -D warnings` | VERIFIED, exit 0 | `cargo clippy: No issues found`. |
| `rtk cargo test -p shieldplus-desktop scan_history::tests --locked` | VERIFIED, exit 0 | 8 passed. |
| `rtk cargo test --workspace --locked` | VERIFIED, exit 0 | 24 passed, 1 ignored (optional ClamAV runtime test). |
| `rtk npm --prefix apps/desktop run typecheck` | VERIFIED, exit 0 | `tsc --noEmit` passed. |
| `rtk npm --prefix apps/desktop run lint` | VERIFIED, exit 0 | ESLint passed. |
| `rtk npm --prefix apps/desktop test` | VERIFIED, exit 0 | 8 tests passed across 2 files. |
| `rtk npm --prefix apps/desktop run build` | VERIFIED, exit 0 | Vite production build passed. |
| `rtk npm --prefix apps/desktop run tauri:build` | VERIFIED, exit 0 | `tauri build --no-bundle`; `target/release/shieldplus-desktop.exe` built. No installer. |
| Native app smoke | VERIFIED, process exit 0 | Native app showed connected Tauri backend and `No saved Quick Scan reports`; see [native smoke](evidence/test-results/native-activity-smoke.md). |
| FigCraft CLI wireframe render | VERIFIED, exit 0 | PNG rendered at 1280×800 from editable SVG; design-only evidence. |

Red-phase TDD check failed as expected before implementation because `list_page`, `by_id`, and `PageOutOfRange` did not exist. After implementation, the focused Rust and Vitest tests passed.

This evidence verifies the history slice only. It does not verify ClamAV/YARA-X operation, a non-empty report page, remediation, Windows Service, USB, continuous monitoring, scheduler, installer, or Sprint 1/2 acceptance.
