# Revision 16 — Test & Verification Results (`v0.1.0-alpha.4`)

- **Branch**: `fix/sprint-14-scan-firewall-ai`
- **Host OS**: Windows 11 x64 (`Microsoft Windows NT 10.0.26300.0`)
- **Product Version**: `0.1.0-alpha.4`
- **Requirement Scope**: `E16-F01` (Versioned pipe & multi-scan), `E16-F02` (Windows Firewall & UAC), `E16-F03` (Ollama AI Chatbot)

## 1. Automated Rust & Workspace Suite

Executed after all source edits (`cargo fmt --all -- --check; cargo clippy --workspace --all-targets --locked -- -D warnings; cargo test --workspace --locked`):

| Check / Crate Target | Passed | Failed | Ignored | Duration / Result |
|---|---:|---:|---:|---|
| `cargo fmt --all -- --check` | - | - | - | `exit 0` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | - | - | - | `exit 0` |
| `shieldplus-contracts` (unit) | 10 | 0 | 0 | `0.00s` |
| `shieldplus-desktop` (Tauri unit + AI tests) | 5 | 0 | 0 | `0.08s` |
| `shieldplus-scanner` (unit) | 11 | 0 | 0 | `0.01s` |
| `shieldplus-scanner` (`scanner_pipeline_tests`) | 7 | 0 | 0 | `0.49s` |
| `shieldplus-scanner` (`yara_scan`) | 1 | 0 | 0 | `0.08s` |
| `shieldplus-scanner` (`clamav_runtime`) | 0 | 0 | 4 | `0.00s` |
| `shieldplus-service` (unit — elevated CLI parser) | 1 | 0 | 0 | `0.00s` |
| `shieldplus-service` (`service_integration`) | 9 | 0 | 0 | `25.60s` |
| `shieldplus-service` (`scm_lifecycle`) | 0 | 0 | 1 | `0.00s` |
| `shieldplus-storage` (`storage_integration`) | 6 | 0 | 0 | `0.10s` |
| `shieldplus-windows` (`windows_adapters`) | 7 | 0 | 0 | `0.43s` |
| **Total Local Workspace Rust Tests** | **57** | **0** | **5** | **`exit 0`** |

## 2. Frontend Checks (`@shieldplus/desktop@0.1.0-alpha.4`)

| Command | Result | Details |
|---|---|---|
| `npm --prefix apps/desktop run typecheck` | `exit 0` | `tsc --noEmit` |
| `npm --prefix apps/desktop run lint` | `exit 0` | `eslint src vite.config.ts` (0 errors, 0 warnings) |
| `npm --prefix apps/desktop run test` | `exit 0` | Vitest `v5.1.2`: 2 files (`api.test.ts` 6, `screens.test.ts` 2), **8 passed, 0 failed** (`656ms`) |
| `npm --prefix apps/desktop run build` | `exit 0` | Vite `dist/` production bundle (`583ms`) |

## 3. Release Packaging (`0.1.0-alpha.4`)

Built via `scripts/build-release.ps1 -ProductVersion '0.1.0-alpha.4'` + `scripts/generate-sbom.mjs` (`exit 0`, checksums in `revisions/Revision_16/evidence/SHA256SUMS.txt`):

| Artifact | Size (bytes) | SHA-256 |
|---|---:|---|
| `ShieldPlus_0.1.0-alpha.4_x64-setup.exe` | 10,043,031 | `70133e918cc0971ff0ef36a12b1392fd0bd11e2e861496f521d7fae37101c4ab` |
| `ShieldPlus_0.1.0-alpha.4_x64-portable.zip` | 14,391,835 | `b0a3fbac36b64f6755988956cd46a24cce1051f470254302630d3473788ae62a` |
| `shieldplus-desktop.exe` | 15,034,880 | `90df21b4afb9802d4a1851492e2de2c1a5b8e9e753fc8bddcb7353e1b8d7de66` |
| `shieldplus-service.exe` | 29,160,960 | `085c9e681b362ded91e127e1957587316159d13c223cd8ea0021c8e18eee34d1` |
| `sbom-spdx.json` | - | Generated SPDX SBOM covering `672` packages |

## 4. Live Portable Binary & Ollama Smoke Verification (`revisions/Revision_16/evidence/native-runtime-metrics.txt`)

- `ServiceVersion`: `0.1.0-alpha.4`, idle RSS `21.12 MiB`, peak RSS `26.98 MiB`.
- `GetRuntimeStatus` (`193 ms`), `GetNetworkOverview` (`49 ms`: 3 live Windows Firewall profiles, 128 active connections, 16 DNS blocked domains).
- Duplicate active scan focus returned identical `jobId` cleanly with zero busy error while distinct concurrent scan B ran simultaneously (`4 ms` dispatch, `MaxConcurrentActiveScansObserved: 2`, `17,699 ms` end-to-end completion, `2` completed history entries).
- Local Ollama `gemma4:e2b` with `think: false`: `21,299 ms` cold load, **`88 ms` warm reply** (`OK`).
