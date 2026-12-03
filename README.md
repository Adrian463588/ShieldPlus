> **Download (`v0.1.0-alpha.6` Pre-release):** [Windows x64 Installer (.exe)](https://github.com/Adrian463588/ShieldPlus/releases/download/v0.1.0-alpha.6/ShieldPlus_0.1.0-alpha.6_x64-setup.exe) · [Portable Bundle (.zip)](https://github.com/Adrian463588/ShieldPlus/releases/download/v0.1.0-alpha.6/ShieldPlus_0.1.0-alpha.6_x64-portable.zip) · [Release notes & SHA-256 checksums](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.6)
>
> **Unsigned pre-release notice:** Alpha installers and portable binaries request Windows Administrator privileges via UAC on launch (`requireAdministrator`) and remain unsigned builds pending EV Authenticode code signing (`E14-F05`). Keep Microsoft Defender and Windows security features enabled.

# ShieldPlus

[![Foundation CI](https://github.com/Adrian463588/ShieldPlus/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Adrian463588/ShieldPlus/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Release](https://img.shields.io/badge/release-v0.1.0--alpha.6-blue.svg)](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.6)

ShieldPlus is a local-first, open-source Windows 11 x64 security suite built with Rust, Tauri v2, React, and TypeScript. It preserves Microsoft Defender, UAC, Secure Boot, Memory Integrity, and Windows Firewall without requiring accounts, VPN interception, or mandatory cloud telemetry.

## Download and run

- **NSIS Windows x64 Installer (`ShieldPlus_0.1.0-alpha.6_x64-setup.exe`)**: Installs `shieldplus-desktop.exe` (with embedded `requireAdministrator` UAC elevation manifest), the `shieldplus-service.exe` local backend, YARA rules (`resources/rules`), local threat/CVE feeds (`resources/feeds`), and the Manifest V3 browser extension (`extensions/shieldplus-browser`) per user under `%LOCALAPPDATA%\ShieldPlus`.
- **Portable Ready-to-Use Bundle (`ShieldPlus_0.1.0-alpha.6_x64-portable.zip`)**: Extract anywhere and launch `shieldplus-desktop.exe` (accept Windows UAC Administrator prompt). The bundled `shieldplus-service.exe`, `resources/`, and `extensions/shieldplus-browser/` are auto-discovered beside the executable without installation.

Optional external integrations managed by the user:
- **ClamAV / FreshClam**: Auto-discovered from bundled `engines\clamav`, standard `Program Files\ClamAV` paths, `PATH`, or `freshclam.conf` `DatabaseDirectory` (debug overrides `SHIELDPLUS_CLAMAV_EXECUTABLE` / `SHIELDPLUS_CLAMAV_DATABASE` also supported in dev builds). Built-in YARA-X scanning works offline out of the box.
- **Local AI Assistant (Ollama)**: Automatically detects a local Ollama runtime on `127.0.0.1:11434` (`GET /api/tags`) on startup, optimizes thinking-capable models (`gemma4:e2b`, `qwen3`, `deepseek-r1`) even with 17+ models installed, preserves `think: false` across tool fallbacks, prewarms the selected local model (`keep_alive: "10m"`, `150s` cold-load timeout) when opening the assistant drawer, recovers non-empty replies cleanly, auto-connects the service backend, and routes English / Bahasa Indonesia prompts through confirmation-gated Rust actions. Cloud chat endpoints remain opt-in and chat-only.

## Project status (Sprint 0–16)

Implemented and verified locally + in CI (`main`, see [Revision 18 acceptance](revisions/Revision_18/ACCEPTANCE.md), [Revision 17 acceptance](revisions/Revision_17/ACCEPTANCE.md), and [User Guide](docs/USER_GUIDE.md)):
- **Core Antivirus, Elevated Launch, Concurrent Multi-Scan & Update Center**: Mandatory Windows UAC `requireAdministrator` manifest on release `.exe` launch (`serviceElevated` telemetry + user-SID named-pipe SDDL), version-isolated per-user Named Pipes (`--local-session` and Windows SCM) with 10s cold-start tolerance, single-pass directory discovery & immediate `Running` transition without `Preparing` stalls, transactional SQLite Smart Cache (`load_clean_smart_cache_map` + batch writes persisted even across `Partial` temp-locked scans), `15,000`-file ClamAV batching with 500ms DB-load heartbeats and two-phase progress weighting, up to 4 concurrent scan jobs (`MAX_CONCURRENT_SCANS = 4` parity across UI & backend) with idempotent active-job focus, native Windows drive/file/folder pickers, accurate post-quarantine `ScanReport` totals, persisted scan history, 5-channel Update Center (GitHub Release OS TLS checks + FreshClam + SHA-256 verified app installer + signed `.zip` offline bundles), and actionable system cleanup.
- **Continuous & Host Protection**: User-space `ReadDirectoryChangesW` folder watcher, removable USB drive detection/scanning, behavior burst alerts, host integrity SHA-256 + Authenticode baselines, alert-only canary folders, bounded PE/WinTrust inspection, and correlated event triage.
- **Firewall, Privacy & Utilities**: Scoped Windows Firewall profile/rules (`*` wildcard, quoted/validated `.exe` path check separating `InvalidInput` vs `Unauthorized`, TCP/UDP/ANY protocol + remote/local port filtering, per-rule Enable/Disable/Delete, single-click profile enablement for turned-off profiles, Active Connections quick-block, direct Administrator execution + UAC `"runas"` fallback for standard-user dev builds, live Windows Firewall reconciliation, and `Reset ShieldPlus rules` preserving OS/third-party policies), DNS domain sinkhole, Manifest V3 browser extension, camera/mic & CVE advisory audits, identity-bound temporary cleanup (`CleanupFileIdentity` / handle verification), Recycle Bin cleanup, storage/hidden-item analysis, hardware/DXGI telemetry, startup toggles, and file shredder.

Remaining production GA gates (documented honestly per `AGENTS.md` §3/§8):
- Binaries are unsigned (`E14-F05` EV Authenticode signing pending).
- User-space folder watching alerts on writes rather than blocking programs at kernel level (`E06-F03` minifilter deferred).
- Elevated system actions (Windows Firewall rules, system-hosts sinkhole, HKLM startup, SCM install) require UAC elevation and separate VM gate testing.

## Build and package from source

### Requirements
- Windows 11 x64 with WebView2 Runtime
- Rust toolchain from [`rust-toolchain.toml`](rust-toolchain.toml) (`x86_64-pc-windows-msvc`, `rustfmt`, `clippy`)
- Visual Studio Build Tools (C++ workload + Windows SDK) and NSIS (bundled/auto-detected by Tauri CLI)
- Node.js 24 and npm

### Verify tests and build release bundle

Run from the repository root:

```powershell
npm --prefix apps/desktop ci
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
npm --prefix apps/desktop run typecheck
npm --prefix apps/desktop run lint
npm --prefix apps/desktop run test

# Build release EXEs, NSIS installer, ready-to-use portable ZIP, and SHA-256 checksums:
.\scripts\build-release.ps1
node .\scripts\generate-sbom.mjs target/release-evidence
```

Release artifacts are written to:
- `target\release\bundle\nsis\ShieldPlus_<version>_x64-setup.exe`
- `target\release\bundle\portable\ShieldPlus_<version>_x64-portable.zip` (and extracted folder `ShieldPlus_<version>_x64-portable\`)
- `target\release\shieldplus-desktop.exe` and `target\release\shieldplus-service.exe`
- `target\release-evidence\SHA256SUMS.txt`, `BUNDLED-RESOURCES.sha256`, `sbom-spdx.json`, and `LICENSE-THIRD-PARTY.md`

## Design and security boundaries

- The React/Tauri frontend is unprivileged; no arbitrary shell execution or unrestricted SQL/file access is exposed over IPC.
- Keep Microsoft Defender, UAC, Secure Boot, Memory Integrity, and Windows Firewall enabled.
- Report `Unsupported`, `Unknown`, and `Degraded` states truthfully; never fabricate scan coverage or hardware metrics.

See [Security policy](SECURITY.md), [threat model](docs/THREAT_MODEL.md), [architecture](docs/ARCHITECTURE.md), [release notes & packaging](docs/RELEASE.md), and [requirements traceability](docs/REQUIREMENTS_TRACEABILITY.md).

## License

ShieldPlus source code is licensed under [GNU GPL v3.0 or later](LICENSE). Third-party crates, npm packages, and optional engines retain their own licenses documented in generated SPDX / notice inventories (`scripts/generate-sbom.mjs`).
