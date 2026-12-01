# Revision 13 — Verification & Test Results

Target OS: Windows 11 Pro x64 (Build 26300, non-administrator host session).

## 1. Automated Code, Lint, Unit & Integration Suites
| Check | Command | Exit | Observed Output Summary |
|---|---|---|---|
| Rust formatting | `cargo fmt --all -- --check` | `0` | Clean workspace formatting. |
| Rust static lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` | `0` | Zero warnings across all crates and test targets. |
| Rust workspace suite | `cargo test --workspace --locked --offline` | `0` | `35 passed; 0 failed; 5 ignored` (`shieldplus-contracts`: 7, `shieldplus-scanner` unit: 11, `scanner_pipeline_tests`: 5, `yara_scan`: 1, `service_integration`: 4, `storage_integration`: 4, `windows_adapters`: 3; ignored: 4 `clamav_runtime`, 1 CI `scm_lifecycle`). |
| Live ClamAV integration | `SHIELDPLUS_CLAMAV_EXECUTABLE="..." SHIELDPLUS_CLAMAV_DATABASE="..." cargo test -p shieldplus-scanner --test clamav_runtime --locked --offline -- --ignored --nocapture --test-threads=1` | `0` | `4 passed; 0 failed` in `36.56s` against local `clamscan.exe` + CVD database. |
| Frontend TypeScript | `npm --prefix apps/desktop run typecheck` | `0` | Zero `tsc --noEmit` errors. |
| Frontend ESLint | `npm --prefix apps/desktop run lint` | `0` | Zero ESLint errors across `src/` & `vite.config.ts`. |
| Frontend unit tests | `npm --prefix apps/desktop run test` | `0` | Vitest: `2 passed (2)` files (`src/api.test.ts`: 3, `src/screens.test.ts`: 2), `5 passed (5)` in `439ms`. |
| Frontend production bundle | `npm --prefix apps/desktop run build` | `0` | Vite built `dist/index.html` (`0.60 kB`), `index-BKKy8xDe.css` (`10.20 kB`), `index-B42hOIQ1.js` (`312.97 kB`) in `327ms`. |

## 2. Clean Crayon v2 Design & Browser UI Verification
- **FigCraft Audit**: `design/clean-crayon-v2.figcraft` validated 129 nodes with audit score `100.0` (0 findings) and overview export [clean-crayon-v2-overview.png](../../design/exports/clean-crayon-v2-overview.png).
- **Playwright Verification (`apps/desktop/dist`)**: Exit `0` — `PLAYWRIGHT UI VERIFICATION PASSED: 0 errors, 0 overflow, 8/8 screens, Light+Dark, 320/768/1024/1440 OK`. Captured screenshots in [evidence/screenshots/](evidence/screenshots/dashboard-desktop-1440.png).

## 3. Packaging, Installer & Live Installed Release Smoke
- **Release Build (`scripts/build-release.ps1`)**: Exit `0` — built `shieldplus-desktop.exe` (`12,236,288` bytes), `shieldplus-service.exe` (`28,761,600` bytes), and `ShieldPlus_0.1.0-alpha.1_x64-setup.exe` (`9,334,715` bytes, `8.90 MiB`). Checksums recorded in [SHA256SUMS.txt](evidence/SHA256SUMS.txt).
- **NSIS Silent Install, In-Place Upgrade & Uninstall**:
  - Clean silent install (`/S`): Exit `0`, installed `15` files under `%LOCALAPPDATA%\ShieldPlus\` preserving `resources/rules/`, `resources/feeds/`, and `extensions/shieldplus-browser/rules/`.
  - In-place reinstall over existing installation (`/S`): Exit `0`, `15` files intact.
  - Silent uninstaller (`uninstall.exe /S`): Exit `0`, installation folder completely removed (`Test-Path == False`).
- **CI Foundation Compatibility (`npm --prefix apps/desktop run tauri:foundation`)**: Exit `0` (`ShieldPlus Foundation_0.1.0-alpha.1_x64-setup.exe`, `2.42 MiB`). Silent install left `1` app `.exe` (`shieldplus-desktop.exe`) + `uninstall.exe`; silent uninstall left `Test-Path == False`.
- **Live Native Release Binary Smoke & Resource Metrics** ([native-runtime-metrics.txt](evidence/native-runtime-metrics.txt)):
  - Service startup + first Win32 pipe IPC latency: `138.4 ms`.
  - `shieldplus-service.exe` RSS idle: `22.16 MB`; post-scan/audit RSS: `24.37 MB`.
  - `shieldplus-desktop.exe` main process RSS: `43.53–43.64 MB`; process tree total including `6` `msedgewebview2.exe` child processes: `368.13 MB`.
  - `startScan` on synthetic `SHIELDPLUS-SAFE-VERIFICATION-MARKER` fixture returned `verdict: "detected"`, `status: "partial"`, `yaraX: "detected"` (`ShieldPlus_Eicar_Heuristic_Test_Pattern`, SHA-256 verified), and truthful `clamav: "unavailable"` when ClamAV DB is absent on default path.
  - Read-only Windows 11 host adapters returned live ConsentStore data (`41` camera, `87` mic), `563` registry apps (`6` CVE matches), live OS mitigations (`SecureBoot`, `HVCI`, `Defender`, `DEP`, `ASLR` enabled; `CFG` unknown), `128` active sockets, `14` startup entries, `128` PnP drivers, `2.30 GB` reclaimable temp/dump preview, and `2` real pending Windows Updates via `Windows Update Agent (COM)`.

## 4. Not Run / Blocked Items
- `scm_lifecycle` (`shieldplus-service` SCM install/recovery) — executes in elevated GitHub-hosted Windows runner CI `service` job.
- `cargo audit` & `cargo deny check` — unavailable locally; execute in CI `rust` job.
- Elevated Firewall rule creation (`E05-F01`), elevated `hosts` DNS sinkhole (`E05-F03`), physical USB unplug-during-scan (`E04-F02`), interactive tray reopen / OS 200% DPI (`E00-F03`), clean-VM wizard cancel (`E00-F01`), VM DST scheduler soak (`E04-F03`), kernel minifilter (`E06-F03`), Authenticode EV signing (`E03-F03` / `E09-F03`), WiX MSI (`E09-F03`), and independent AV lab (`E09-F04`).
