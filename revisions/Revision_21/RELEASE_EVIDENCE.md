# Alpha.8 candidate evidence

6 December 2026. Windows 11 Pro x64, build 26300. The packages and logs are stored in the worktree's ignored build output.

| Artifact | Bytes | SHA-256 |
|---|---:|---|
| NSIS setup, `e3687c6` | 10,077,838 | `d507318cd93d00365e1f26926670e5f66e4987b0345267d971a9f6ebb4a853e3` |
| Portable ZIP, `e3687c6` | 15,092,525 | `75c5da59350a4e26d2122b328aa06857948f7ea182e7f0c1374230e4b77b53b4` |
| NSIS setup, `efe8731` | 10,076,929 | `8d93f871a1bf58e1cca6fa208945b256aeb1a90771f64a6598479aca58b62553` |
| Portable ZIP, `efe8731` | 15,092,392 | `3c6648eabbb2306966378671f3eea2c8b7494696b3201bbbe162c3cf7dc7154d` |

`scripts/build-release.ps1` and `scripts/generate-sbom.mjs` exited 0. Four artifact hashes and lengths matched. The archived executables and twelve packaged resources matched the verified bytes. The SPDX 2.3 SBOM lists 672 distinct package IDs. Windows reported `NotSigned` for setup, the desktop executable, and the service executable. The available local certificate stores had zero code-signing certificates.

`cargo fmt --all -- --check`, strict workspace Clippy, and `cargo test --workspace --locked` exited 0. The workspace reported 74 passed, zero failed, and five opt-in checks skipped by default. The four ClamAV opt-in tests passed separately using the installed engine, existing signature database, and benign fixtures in 75.22 seconds. Frontend typecheck, ESLint, Vite build, and ten Vitest tests passed. Production `npm audit` reported zero vulnerabilities. Tauri, npm, the npm lockfile, and all six Cargo workspace packages agree on `0.1.0-alpha.8`.

The debug WebView2 smoke test exited 0. It used a disposable service database and WebView profile, verified the canary workflow, and scanned one real benign file. The dark engine-coverage heading measured 14:1 contrast and reduced motion was active. Activity filters had an accessible name, and the main pane fit the tested viewports from 1024×640 to 1920×1080 with emulated device pixel ratios of 1, 1.5, and 2. [Activity screenshot](evidence/screenshots/S13R-F09_activity-native-dark_20261206T065343Z.png).

Ollama `0.40.21` responded on loopback. On `e3687c6`, the native assistant selected the existing local `gemma4:e2b` model and read the most recent scan after receiving a request that named a quick scan. The card showed the job ID and actual custom scan result from the disposable database, including the ClamAV and YARA-X outcomes. The model stream completed without the degraded fallback. The test exited 0.

A short idle check measured the isolated release sidecar over five three-second samples. Its working set was 21.62 MiB and private commit was 6.21 MiB. Host-normalized CPU ranged from 0 to 0.032% on 16 logical processors. The full process tree and ten-minute workload remain unmeasured.

Windows Release verification passed on `efe8731` and `e3687c6`. The latest run rebuilt both packages, ran the Rust suite, and exercised the active-sidecar refusal, upgrade, rollback, clean install, and removal. Publication was skipped for the manual branch run. [Latest release verification](https://github.com/Adrian463588/ShieldPlus/actions/runs/47621879970).

Foundation CI passed on `efe8731` and `e3687c6`, including the isolated Windows SCM lifecycle, desktop foundation install and removal, `cargo audit`, and `cargo deny check`. The existing allowed unmaintained warning for `chrono` remains recorded. [Latest runtime CI](https://github.com/Adrian463588/ShieldPlus/actions/runs/47621882212), [RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0543).

The first local workspace run after the privacy follow-up failed because the filesystem burst test observed no alert after a fixed delay. In `fbe2387`, the fixture writes a benign readiness probe and waits until the service observes it. It then emits the burst and waits for an actual alert through IPC. The production watcher and its thresholds retain their existing implementation. The full local workspace recheck passed, with 74 tests passing and five opt-in checks skipped. The focused watcher test passed three consecutive runs, and the hosted Rust workspace step passed on the test commit. [Test commit CI](https://github.com/Adrian463588/ShieldPlus/actions/runs/47622487931).
