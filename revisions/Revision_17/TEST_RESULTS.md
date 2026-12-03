# Revision 17 — Test & Verification Results (`v0.1.0-alpha.5`)

- **Branch**: `fix/sprint-15-uac-scan-firewall-ai`
- **Host OS**: Windows 11 x64
- **Product Version**: `0.1.0-alpha.5`
- **Requirement Scope**: `E17-F01` (Release `requireAdministrator` UAC manifest & `serviceElevated` / user-SID pipe ACL), `E17-F02` (Inline Smart-Cache streaming progress, `4`-scan UI parity & tray auto-start), `E17-F03` (Firewall path validation, `InvalidInput` vs `Unauthorized` mapping & profile enablement), `E17-F04` (Fast Ollama discovery for 17+ models, staged HTTP 400 fallback preserving `think: false`, plain-text recovery & action auto-connect)

## 1. Automated Rust & Workspace Suite

Executed after bumping to `0.1.0-alpha.5` (`cargo update --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`):

| Check / Crate Target | Passed | Failed | Ignored | Duration / Result |
|---|---:|---:|---:|---|
| `cargo fmt --all -- --check` | - | - | - | `exit 0` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | - | - | - | `exit 0` (`25.85s`) |
| `shieldplus-contracts` (unit) | 10 | 0 | 0 | `0.01s` |
| `shieldplus-desktop` (Tauri unit + AI tests) | 6 | 0 | 0 | `0.11s` |
| `shieldplus-scanner` (unit) | 11 | 0 | 0 | `0.01s` |
| `shieldplus-scanner` (`scanner_pipeline_tests`) | 8 | 0 | 0 | `0.97s` |
| `shieldplus-scanner` (`yara_scan`) | 1 | 0 | 0 | `0.12s` |
| `shieldplus-scanner` (`clamav_runtime`) | 0 | 0 | 4 | `0.00s` (requires explicit ClamAV test env) |
| `shieldplus-service` (unit — elevated CLI parser) | 1 | 0 | 0 | `0.00s` |
| `shieldplus-service` (`service_integration`) | 10 | 0 | 0 | `28.58s` |
| `shieldplus-service` (`scm_lifecycle`) | 0 | 0 | 1 | `0.00s` (CI disposable runner only) |
| `shieldplus-storage` (`storage_integration`) | 6 | 0 | 0 | `0.10s` |
| `shieldplus-windows` (`windows_adapters`) | 8 | 0 | 0 | `0.62s` |
| **Total Local Workspace Rust Tests** | **61** | **0** | **5** | **`exit 0`** |

## 2. Frontend Checks (`@shieldplus/desktop@0.1.0-alpha.5`)

| Command | Result | Details |
|---|---|---|
| `npm --prefix apps/desktop run typecheck` | `exit 0` | `tsc --noEmit` |
| `npm --prefix apps/desktop run lint` | `exit 0` | `eslint src vite.config.ts` (0 errors, 0 warnings) |
| `npm --prefix apps/desktop run test` | `exit 0` | Vitest `v5.1.2`: 2 files (`screens.test.ts` 2, `api.test.ts` 7), **9 passed, 0 failed** (`673ms`) |
| `npm --prefix apps/desktop run build` | `exit 0` | Vite `dist/` production bundle (`604ms`) |

## 3. Release Packaging & UAC Manifest Check (`0.1.0-alpha.5`)

Built via `scripts/build-release.ps1 -ProductVersion '0.1.0-alpha.5'` + `scripts/generate-sbom.mjs` (`exit 0`, checksums in `revisions/Revision_17/evidence/SHA256SUMS.txt`):

| Artifact | Size (bytes) | SHA-256 |
|---|---:|---|
| `ShieldPlus_0.1.0-alpha.5_x64-setup.exe` | 10,048,822 | `1884eb76e74bad09bcbc381913f849875f6dc1feb85b04d35230990159ccd870` |
| `ShieldPlus_0.1.0-alpha.5_x64-portable.zip` | 14,414,539 | `8bc7eb67354754865fda550bed23b06d292e6e1c208bd4931ec7f679a9b890a8` |
| `shieldplus-desktop.exe` | 15,107,584 | `2cdbbc6e0dee200ead11ace09d96c11685942c926b4217f4a2f955562fb9e81a` |
| `shieldplus-service.exe` | 29,177,856 | `d74993b5e6a8de3287afcff0f4f117db67b339545c6ca622316baecf2093fde6` |
| `sbom-spdx.json` | - | Generated SPDX SBOM covering `672` packages |

- Verified embedded Win32 strings in both standalone and portable `shieldplus-desktop.exe`: `requireAdministrator`, `Microsoft.Windows.Common-Controls`, and `__TAURI_BUNDLE_TYPE_VAR_UNK`.
- Non-elevated `CreateProcess` invocation of `shieldplus-desktop.exe` failed as designed with Win32 `WinError 740` (`ERROR_ELEVATION_REQUIRED`), confirming Explorer/shell UAC prompt enforcement.

## 4. Live Portable Binary, Ollama & Playwright UI Evidence (`revisions/Revision_17/evidence/`)

- `native-runtime-metrics.txt`: `ProductVersion: 0.1.0-alpha.5`, `RequireAdministratorManifestEmbedded: True`, `DirectNonElevatedLaunchWinError740: True`, `ServiceVersion: 0.1.0-alpha.5`, `LatencyGetRuntimeStatusMs: 53`, `LatencyGetNetworkOverviewMs: 52` (`FirewallProfilesCount: 3`, `ActiveConnectionsCount: 128`, `DnsBlockedDomainsCount: 16`), `DuplicateScanIdempotentMatch: True`, `ConcurrentSmartScanScannedFiles: 20`, `ConcurrentSecondScanScannedFiles: 12`, live `OllamaModel: gemma4:e2b` with `think: false` (`OllamaThinkFalseColdLatencyMs: 246`, `OllamaThinkFalseWarmLatencyMs: 123`, reply `"OK"`).
- Playwright responsive screenshots (`0` console/page errors, `0` horizontal overflow): `ui-dashboard-1440.png`, `ui-dashboard-dark-1440.png`, `ui-scan-375.png`, `ui-firewall-1440.png`.
