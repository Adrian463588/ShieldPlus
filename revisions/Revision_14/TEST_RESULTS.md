# Revision 14 — Verification & Test Results

Target OS: Windows 11 Pro x64 (Build 26300, non-administrator session, NVIDIA GeForce RTX 2060 6 GB).

## 1. Automated Code, Lint, Unit & Integration Suites
| Check | Command | Exit | Observed Result |
|---|---|---|---|
| Rust formatting | `cargo fmt --all -- --check` | `0` | Clean workspace formatting. |
| Rust static lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` | `0` | Zero warnings across all crates & test targets. |
| Rust workspace tests | `cargo test --workspace --locked --offline` | `0` | `43 passed, 5 ignored` across `19 suites` (contracts +9, windows +4, storage +4, service +6, desktop +3 AI/Ollama mock & safety, scanner unit/pipeline/YARA +17; ignored: 4 `clamav_runtime` needing external `.cvd` DB, 1 elevated `scm_lifecycle`). |
| Frontend TypeScript | `npm --prefix apps/desktop run typecheck` | `0` | Zero `tsc --noEmit` errors. |
| Frontend ESLint | `npm --prefix apps/desktop run lint` | `0` | Zero ESLint errors or warnings. |
| Frontend Vitest | `npm --prefix apps/desktop run test` | `0` | `2 passed (2)` files (`api.test.ts`: 4, `screens.test.ts`: 2), `6 passed (6)` tests. |
| Frontend bundle | `npm --prefix apps/desktop run build` | `0` | Built `dist/` cleanly in `907ms`. |

## 2. Clean Crayon v2 Design & Browser QA
- **FigCraft Audit**: `design/clean-crayon-v2.figcraft` (`145` nodes across 9 screens) passed with score `100.0` (`0` high/medium/low findings), exported to [clean-crayon-v2-overview.png](../../design/exports/clean-crayon-v2-overview.png).
- **Playwright Verification (`apps/desktop/dist`)**: Exit `0` — `0` console errors, `0` page errors, `0` horizontal overflow at `320px`, `768px`, `1024px`, and `1440px` in Light and Dark modes, verified `Assistant` launcher >=44px target & `Escape` focus restoration ([screenshots](evidence/screenshots/assistant-open-1440.png)).

## 3. Live Ollama RTX 2060 & Release Installer Runtime Metrics
- **Ollama `0.40.19` (`gemma4:e2b`)** ([ollama-rtx2060-benchmark.txt](evidence/ollama-rtx2060-benchmark.txt)):
  - Reused `13` local models + `4` `:cloud` tags with zero mandatory login/downloads.
  - `gemma4:e2b` capabilities: `['completion', 'vision', 'audio', 'tools', 'thinking']`.
  - Cold warmup: `55614.6 ms` (`55.2 tok/s`). Warm EN QA: `ttft=2384.9 ms`, `total=2548.8 ms` (`95.4 tok/s`). Warm ID QA: `ttft=3172.1 ms`, `total=3349.1 ms` (`94.3 tok/s`). Warm tool call (`startQuickScan`): `2401.1 ms`. VRAM: `1260 MiB -> 4234 MiB / 6144 MiB`.
- **NSIS Packaging & Live Release Service** ([native-runtime-metrics.txt](evidence/native-runtime-metrics.txt)):
  - `scripts/build-release.ps1`: Built `ShieldPlus_0.1.0-alpha.1_x64-setup.exe` (`9.43 MiB`), `shieldplus-desktop.exe` (`14.50 MB`), `shieldplus-service.exe` (`28.96 MB`).
  - NSIS silent install/in-place upgrade/uninstall: Exit `0`, `15` files clean install -> completely removed on `/S` uninstall.
  - Live Win32 pipe smoke: IPC connect `448.1 ms`, service RSS idle `23.19 MB`, hardware (`CPU=31%`, `RAM=51%/39.4 GB`, `RTX 2060`, `3` disks, `Temp=Unknown`), `500` HKLM/HKCU software apps, `notepad.exe` PE64 + `Verified` Authenticode, baseline tamper detection (`modifiedHash`), concurrent 61-file scan + `gemma4:e2b` (`40853.8 ms`, post-scan service RSS `29.59 MB`).
  - Checksums & SBOM: [SHA256SUMS.txt](evidence/SHA256SUMS.txt), [sbom-spdx.json](evidence/sbom-spdx.json) (`672` packages).

## 4. Not Run / Blocked Items
- `E14-F05` EV Authenticode signing, WiX MSI, and isolated clean VM install check (`signtool.exe` / `wix` unavailable on host).
- `clamav_runtime` ignored tests & `scm_lifecycle` & `cargo audit`/`cargo deny` (host lacks ClamAV `.cvd` file on default path; SCM elevation & security scanners execute in CI/elevated VM).
- Pre-existing GA blockers (`E03-F03`, `E04-F02` physical USB unplug, `E04-F03` VM DST soak, `E05-F01`/`E05-F03` elevated firewall/hosts, `E05-F04` browser E2E, `E06-F03` kernel minifilter, `E09-F04` lab test) remain `BLOCKED`/`NOT RUN`.
