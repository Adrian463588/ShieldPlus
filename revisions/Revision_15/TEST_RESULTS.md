# Revision 15 — Test & Verification Results (`v0.1.0-alpha.3`)

- **Branch**: `fix/sprint-13-functional-reliability`
- **Host OS**: Windows 11 x64 (`Microsoft Windows NT 10.0.26300.0`)
- **Product Version**: `0.1.0-alpha.3`
- **Requirement Scope**: `BUG-001`–`BUG-010` / `E15-F01`–`E15-F06`

## 1. Automated Rust & Workspace Suite

Executed after all source edits (`cargo fmt --all -- --check; cargo clippy --workspace --all-targets --locked -- -D warnings; cargo test --workspace --locked`):

| Check / Crate Target | Passed | Failed | Ignored | Duration / Result | Notes |
|---|---:|---:|---:|---|---|
| `cargo fmt --all -- --check` | - | - | - | `exit 0` | Clean workspace formatting |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | - | - | - | `exit 0` | Zero warnings |
| `shieldplus-contracts` (unit) | 10 | 0 | 0 | `0.00s` | Includes Sprint 13 contracts & backward compatibility |
| `shieldplus-desktop` (Tauri unit) | 4 | 0 | 0 | `0.06s` | Includes staged installer path & AI safety validation |
| `shieldplus-scanner` (unit) | 11 | 0 | 0 | `0.00s` | ClamAV parser, stderr bounds, exit & date tests |
| `shieldplus-scanner` (`scanner_pipeline_tests`) | 7 | 0 | 0 | `0.86s` | Streaming progress (`Preparing`/`Running`), 5-channel updates, offline rollback |
| `shieldplus-scanner` (`yara_scan`) | 1 | 0 | 0 | `0.06s` | Benign YARA-X compilation & detection |
| `shieldplus-scanner` (`clamav_runtime`) | 0 | 0 | 4 | `0.00s` | Explicitly `#[ignore]`d pending manual env DB overrides; covered by `service_integration` |
| `shieldplus-service` (`service_integration`) | 8 | 0 | 0 | `20.70s` | Real `clamscan.exe` + `D:\Antivirus\database`, concurrent multi-scan, auto-quarantine, drives, 5-channel updates, pipe auth |
| `shieldplus-service` (`scm_lifecycle`) | 0 | 0 | 1 | `0.00s` | Reserved for disposable Windows CI runner SCM test |
| `shieldplus-storage` (`storage_integration`) | 6 | 0 | 0 | `0.11s` | SQLite v4 `update_channel_state`, optimistic concurrency, v1 migration |
| `shieldplus-windows` (`windows_adapters`) | 6 | 0 | 0 | `0.42s` | Native drives (`GetLogicalDriveStringsW`), WinHTTP allowlist, named pipe SID auth |
| **Total Local Workspace Rust Tests** | **53** | **0** | **5** | **`exit 0`** | **Zero failures** |

## 2. Frontend TypeScript, Lint, Unit & Production Bundle

Executed at `0.1.0-alpha.3`:

| Command | Result | Scope / Counts |
|---|---|---|
| `npm --prefix apps/desktop run typecheck` | `exit 0` | `tsc --noEmit` across React/TypeScript sources |
| `npm --prefix apps/desktop run lint` | `exit 0` | `eslint src vite.config.ts` (0 errors/warnings) |
| `npm --prefix apps/desktop run test` | `exit 0` | Vitest `v5.1.2`: 2 test files (`api.test.ts` 5, `screens.test.ts` 2), **7 passed, 0 failed** (`402ms`) |
| `npm --prefix apps/desktop run build` | `exit 0` | Vite `dist/` bundle (`282ms`) |

## 3. Release Packaging (`0.1.0-alpha.3`)

Executed via `scripts\build-release.ps1 -EvidenceDirectory 'target\release-alpha3-evidence' -ProductVersion '0.1.0-alpha.3'` (`exit 0`, outputs in `revisions/Revision_15/evidence/`):

| Artifact | Size (bytes) | SHA-256 (`SHA256SUMS.txt`) |
|---|---:|---|
| `ShieldPlus_0.1.0-alpha.3_x64-setup.exe` | 10,002,730 | `0c8dad053cafa9f460b9fef15eb32f47fcde17f7f9129cf91eaa03985552e05d` |
| `ShieldPlus_0.1.0-alpha.3_x64-portable.zip` | 14,346,700 | `32d9486b30b6eb53eb477d47db09cef3ec146c1201005e6f8c82dbac74dc4f44` |
| `shieldplus-desktop.exe` | 14,901,760 | `bfc76248c6a79258b5c8c824af7e668cc6b3a851da9ba4a8b011e6a278d9172e` |
| `shieldplus-service.exe` | 29,145,600 | `8c2b0de854d323014ec2855bda574e47342d390f38b175cd867aba4ff54dacd5` |
| `sbom-spdx.json` | 338,728 | Generated SPDX SBOM covering `672` packages |

## 4. Live Portable Binary Smoke Test (Named Pipe & Network/ClamAV Integration)

Executed against compiled `target\release-alpha3\release\bundle\portable\ShieldPlus_0.1.0-alpha.3_x64-portable\shieldplus-service.exe` in isolated `--local-session --pipe-name ... --data-dir ...` mode on Windows 11 (`revisions/Revision_15/evidence/native-runtime-metrics.txt`):

- `GetRuntimeStatus`: Verified `clamav` (`1.5.3` / sig `28096`), `yaraX` (`yaraRules-1`), `localSession` mode.
- `ListScanDrives`: Returned real host fixed volumes (`C:\`, `D:\`, `E:\`) with total & free bytes.
- `CheckUpdates`: Live WinHTTP OS-TLS query to GitHub Releases compared local `0.1.0-alpha.3` (`upToDate`) against `0.1.0-alpha.2`, detected ClamAV remote `1.5.5` vs local `1.5.3`, flagged stale ClamAV definitions (`updateAvailable`), and verified bundled YARA rules + threat intel (`2026.12.01-1`).
- Dual concurrent `StartScan` (`custom` folders `scan_a` and `scan_b`, 8 benign files each): Dispatched non-blockingly (`2 ms`), observed **2 active jobs concurrently** via `GetActiveScans` (`running`, `filesDiscovered: 8`, `filesAnalyzed: 8`, `"Loading ClamAV signature database & scanning..."`), completed both cleanly (`13,074 ms` total), and persisted both `completed` records in SQLite `GetScanHistory`.
- `PreviewCleanup`: Returned scoped cleanup analysis (`172`-byte response without modifying registry/system files).

## 5. Browser UI / Responsive QA (Playwright)

- Inspected built `dist/` (`vite preview`, `http://127.0.0.1:1421`) across `1024x640`, `1366x768`, and `1920x1080` in Light & Dark themes.
- Observed **0 console errors**, **0 console warnings**, **0 horizontal scrollbars**, keyboard-accessible dialogs/tabs, and clean English/Indonesian parity.
- Screenshots archived under `revisions/Revision_15/evidence/screenshots/`.

## 6. Unavailable Local Tools / Deferred Gates

- `E14-F05` EV Authenticode signing: **BLOCKED** (no EV certificate / HSM configured).
- `cargo-audit` / `cargo-deny` / `tauri-driver` local binaries: **NOT RUN** on host (verified through GitHub Actions CI workflow).
