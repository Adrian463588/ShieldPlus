# Test results

Environment: Windows 11 Pro x64 `10.0.26300`, build `26300`. Source baseline: `3821d12`. Raw local command output is in ignored files under `evidence/raw-logs/`; it is not committed because logs contain host-specific paths. The summarized output below records command and real exit code.

| Command / check | Result | Expected / actual |
|---|---|---|
| `rtk proxy cargo fmt --all -- --check` | VERIFIED, exit 0 | Formatting check passed. |
| `rtk proxy cargo clippy --workspace --all-targets --locked -- -D warnings` | VERIFIED, exit 0 | Clippy completed without warnings. |
| `rtk proxy cargo test --workspace --locked` | VERIFIED, exit 0 | 15 passed, 0 failed; one optional ClamAV runtime test ignored by default. Includes one deterministic benign YARA-X rule test. |
| Explicit `cargo test -p shieldplus-scanner --test clamav_runtime --locked -- --ignored --nocapture` with local executable/database env | VERIFIED, exit 0 | One benign-file ClamAV adapter test passed on ClamAV 1.5.3. No malware fixture; signature freshness and detection coverage not asserted. |
| `rtk proxy npm --prefix apps/desktop run typecheck` | VERIFIED, exit 0 | TypeScript check passed. |
| `rtk proxy npm --prefix apps/desktop run lint` | VERIFIED, exit 0 | ESLint passed. |
| `rtk proxy npm --prefix apps/desktop run test` | VERIFIED, exit 0 | 2 files / 6 tests passed. Tauri API is mocked in these tests. |
| `rtk proxy npm --prefix apps/desktop run build` | VERIFIED, exit 0 | Vite production frontend bundle built. |
| `rtk proxy npm --prefix apps/desktop run tauri:build` | VERIFIED, exit 0 | Tauri release binary compiled with `--no-bundle`; no installer was created. |
| Sprint pack / Markdown validation | VERIFIED, exit 0 | All 12 imported planning files have SHA-256 hashes identical to the supplied pack; relative local links in 32 reviewed Markdown files resolve. |
| Local `rtk proxy cargo audit --locked` | BLOCKED, exit 101 | Local Cargo reported `audit` subcommand unavailable. GitHub Actions ran the pinned tool successfully; see CI evidence below. |
| Local `rtk proxy cargo deny check` | BLOCKED, exit 101 | Local Cargo reported `deny` subcommand unavailable. GitHub Actions ran the pinned tool successfully; see CI evidence below. |
| GitHub Actions Foundation CI on PR #3 | VERIFIED, both runs passed | Runs [46527225802](https://github.com/Adrian463588/ShieldPlus/actions/runs/46527225802) and [46527274685](https://github.com/Adrian463588/ShieldPlus/actions/runs/46527274685) passed `rust`, `desktop`, and GitGuardian. CI executed fmt, Clippy, workspace tests, `cargo audit`, `cargo deny check`, npm audit, typecheck, frontend tests/build, and Tauri `--no-bundle` build. This does not verify Windows service, driver, firewall, USB, scheduler, installer, or full security behavior. |

Not run: native UI automation (`tauri-driver`/Edge WebDriver unavailable), service install/recovery, firewall/WFP enforcement, network/DNS/browser flows, USB arrival/removal, schedule recovery, FreshClam update, quarantine, EICAR, performance benchmark, installer/uninstaller, or independent review. These results validate a development slice only; they do not pass Sprint 1–3 acceptance.
