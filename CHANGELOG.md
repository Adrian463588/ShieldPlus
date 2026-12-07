# Changelog

All notable changes to ShieldPlus are recorded here. Downloadable builds live on [GitHub Releases](https://github.com/Adrian463588/ShieldPlus/releases).

## [Unreleased] — `0.1.0-alpha.8` candidate (hardened on `main`)

### Added
- **Service profile concurrency lock (`service.lock`)**: Exclusive `FILE_SHARE_NONE` lock on `data_dir` prevents multiple portable or local service processes from mutating the same SQLite database and quarantine vault concurrently.
- **Per-engine scan provenance & canary hardening**: Scan reports persist separate ClamAV and YARA-X outcomes plus definition/rule generations (`S13R-F03`); synthetic canary monitoring creates unique markers that latch once per activation without touching user files (`S13R-F07`).
- **Offline bundle expiration (`expiresAtUnixSeconds`)**: Optional cryptographically signed manifest expiry checked on import (`BundleError::Expired`, `S13R-F04`) while preserving V1 bundled manifests.
- **Activity & grounded AI evidence UX**: Added `canary` and `integrity` category filters in `ActivityView` (`S13R-F05`) and EN/ID incident-evidence assistant routing citing exact job, baseline, and correlation IDs (`S13R-F11`).
- **Installer active-sidecar Restart Manager guard (`sidecar-guard.nsh`)**: Refuses in-place setup/uninstall with exit code `3` when `shieldplus-service.exe` is still running (`S13R-F02`).
- **Automated 96-state UI accessibility & scaling runner**: Added `scripts/verify-ui-accessibility.mjs` covering 8 routes across 100%–200% scale factors, `320px`–`1440px` viewports, Dark/Light themes, `reduced-motion`, keyboard `Tab + Enter` activation, and labeled control checks (`S13R-F09`).
- **Humanized documentation & manual acceptance guide**: Redesigned `README.md` for novice users through security researchers, aligned `SECURITY.md` and `docs/RELEASE.md`, and recorded `Revision_22` evidence + manual OS validation procedure.

### Security
- Sanitized untrusted incident summaries, signature names, paths, and prior chat turns in the Tauri AI adapter against ASCII control bytes, Unicode bidirectional overrides, and indirect prompt-injection strings (`sanitize_untrusted_text`).

### Verified
- Hosted Windows `Release` lifecycle verification (`test-product-installer.ps1`) exercised `v0.1.0-alpha.7` → `0.1.0-alpha.8` upgrade, exit-code-3 active-sidecar refusal, rollback to `alpha.7` with DB/profile/Ollama preservation, clean install/uninstall, and 672-package SPDX SBOM (`47621879970` / `47609827173`). Tagging `v0.1.0-alpha.8` remains blocked pending an EV Authenticode certificate (`E14-F05` / `S13R-F10`).

---

## [v0.1.0-alpha.7] — 2026-12-05 (latest published GitHub prerelease)

- Updated `README.md` with banner, direct download links, and 9-screen dark-mode gallery (`docs/screenshots/`).
- Simplified GitHub Actions CI (`ci.yml`) and updated `wasmtime` `48.0.10 -> 48.0.11` (`RUSTSEC-2026-0633..0648`).
- Published NSIS setup `.exe`, portable `.zip`, `SHA256SUMS.txt`, and SPDX SBOM.

## [v0.1.0-alpha.6] — earlier Sprint 16 prerelease

- Single-pass discovery, immediate `Running` transition, transactional SQLite Smart Cache batching, `15,000`-file ClamAV batching with database-load heartbeats, `10s` cold pipe startup, and background Ollama model warm-up (`keep_alive: "10m"`).

## [v0.1.0-alpha.1] — source foundation preview

- Initial Rust workspace (`shieldplus-contracts`, `shieldplus-scanner`, `shieldplus-service`, `shieldplus-storage`, `shieldplus-windows`), Tauri shell, CI workflows, and threat model documentation.
