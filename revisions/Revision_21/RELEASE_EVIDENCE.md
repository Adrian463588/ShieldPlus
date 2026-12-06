# Alpha.8 candidate evidence

6 December 2026. Local build from `efe8731ac35ebc25f98bc710508472c44a87e001` on Windows 11 Pro x64, build 26300. The setup and archive are stored in the worktree's ignored build output.

| Artifact | Bytes | SHA-256 |
|---|---:|---|
| NSIS setup | 10,076,929 | `8d93f871a1bf58e1cca6fa208945b256aeb1a90771f64a6598479aca58b62553` |
| Portable ZIP | 15,092,392 | `3c6648eabbb2306966378671f3eea2c8b7494696b3201bbbe162c3cf7dc7154d` |

`scripts/build-release.ps1` and `scripts/generate-sbom.mjs` exited 0. Four artifact hashes and lengths matched. The archived executables and twelve packaged resources matched the verified bytes. The SPDX 2.3 SBOM lists 672 distinct package IDs. Windows reported `NotSigned` for setup, the desktop executable, and the service executable. The available local certificate stores had zero code-signing certificates.

`cargo fmt --all -- --check`, strict workspace Clippy, and `cargo test --workspace --locked` exited 0. The workspace reported 74 passed, zero failed, and five opt-in checks skipped by default. The four ClamAV opt-in tests passed separately using the installed engine, existing signature database, and benign fixtures in 75.22 seconds. Frontend typecheck, ESLint, Vite build, and ten Vitest tests passed. Production `npm audit` reported zero vulnerabilities. Tauri, npm, the npm lockfile, and all six Cargo workspace packages agree on `0.1.0-alpha.8`.

The debug WebView2 smoke test exited 0. It used a disposable service database and WebView profile, verified the canary workflow, and scanned one real benign file. The dark engine-coverage heading measured 14:1 contrast and reduced motion was active. Activity filters had an accessible name, and the main pane fit the tested viewports from 1024×640 to 1920×1080 with emulated device pixel ratios of 1, 1.5, and 2. [Activity screenshot](evidence/screenshots/S13R-F09_activity-native-dark_20261206T065343Z.png).

Ollama `0.40.21` responded on loopback. The native assistant selected the existing local `gemma4:e2b` model and ran a read-only request for the most recent scan. The card showed the job ID from the disposable database and the actual ClamAV and YARA-X outcomes. The model stream completed without the degraded fallback. The test exited 0.

A short idle check measured the isolated release sidecar over five three-second samples. Its working set was 21.62 MiB and private commit was 6.21 MiB. Host-normalized CPU ranged from 0 to 0.032% on 16 logical processors. The full process tree and ten-minute workload remain unmeasured.

Windows Release verification passed on `efe8731`. It rebuilt both packages, ran the Rust suite, and exercised the active-sidecar refusal, upgrade, rollback, clean install, and removal. Publication was skipped for the manual branch run. [Release verification](https://github.com/Adrian463588/ShieldPlus/actions/runs/47619664421).

Foundation CI also passed on `efe8731`, including the isolated Windows SCM lifecycle, desktop foundation install and removal, `cargo audit`, and `cargo deny check`. The existing allowed unmaintained warning for `chrono` remains recorded. [Foundation CI](https://github.com/Adrian463588/ShieldPlus/actions/runs/47619666033), [RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0543).
