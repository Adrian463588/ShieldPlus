<p align="center">
  <img src="docs/screenshots/banner.jpg" alt="ShieldPlus — Local-First Windows Security Suite" width="100%" />
</p>

<div align="center">

# ShieldPlus Security Suite

**An open-source, local-first Windows 10/11 security suite written in Rust, Tauri v2, and React.**  
Built to work **alongside** Microsoft Defender and Windows Firewall — no account, no VPN interception, and no mandatory cloud uploads.

[![Foundation CI](https://github.com/Adrian463588/ShieldPlus/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Adrian463588/ShieldPlus/actions/workflows/ci.yml)
[![Public Release v0.1.0-alpha.7](https://img.shields.io/badge/public%20release-v0.1.0--alpha.7-blue.svg)](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.7)
[![Candidate 0.1.0-alpha.8](https://img.shields.io/badge/main%20candidate-0.1.0--alpha.8-amber.svg)](#versioning--release-status)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-green.svg)](LICENSE)

[Install (`v0.1.0-alpha.7`)](#installation) · [How It Works](#how-shieldplus-works) · [Screenshots](#menu-screenshots) · [AI Assistant](#local-ai-assistant-ollama) · [Architecture](#architecture-overview) · [Build & Test](#build-from-source) · [FAQ](#troubleshooting--faq)

</div>

---

## What ShieldPlus Does

ShieldPlus gives Windows users a local control panel for on-demand malware scanning, file quarantine, firewall rules, privacy auditing, disk cleanup, and optional local AI explanations.

Traditional consumer suites often disable built-in Windows defenses, bundle telemetry agents, or lock basic controls behind subscriptions. ShieldPlus takes the opposite approach: Microsoft Defender, UAC, Secure Boot, and Windows Firewall stay on, while all scanning, rule management, and storage remain local on your PC.

**Who should use it:**
- **Students & everyday Windows users** looking for transparent Quick/Full/Custom scans, temp-file cleanup, and privacy checks without adware or background bloat.
- **Software & systems engineers** who want inspectable Windows Firewall (`INetFwPolicy2`), YARA-X, ClamAV, and SQLite security tooling with open source code.
- **Security researchers** studying least-privilege Windows service IPC, encrypted quarantine journals, signed offline rule bundles, and bounded PE inspection.

> **Important scope notice:** ShieldPlus is an active pre-release alpha (`v0.1.0-alpha.7` public installer; `0.1.0-alpha.8` on `main`). Folder monitoring runs in user space rather than as a kernel minifilter driver, and release binaries are unsigned pending EV Authenticode code signing (`E14-F05`). Keep Microsoft Defender active.

---

## Versioning & Release Status

| Channel | Version | Purpose & Status |
|---|---|---|
| **Public GitHub Release** | [`v0.1.0-alpha.7`](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.7) | Latest downloadable NSIS installer (`.exe`) and portable `.zip` with `SHA256SUMS.txt` and SPDX SBOM. Unsigned. |
| **`main` Candidate Source** | `0.1.0-alpha.8` | Includes per-engine scan provenance, alert-only canary hardening, Restart Manager NSIS setup guard, exclusive profile lock (`service.lock`), bundle expiration enforcement, and indirect prompt-injection filtering. Tagging is intentionally held until an EV Authenticode certificate is configured in CI (`S13R-F10`). |

---

## Core Capabilities

- **On-Demand & Concurrent Malware Scanning:** Quick, Full (drive selector), and Custom (file/folder pickers) modes using built-in **YARA-X** rules plus auto-detected **ClamAV/FreshClam**, single-pass reparse-safe traversal, SQLite Smart Cache, pause/resume/cancel, and up to 4 concurrent jobs.
- **Encrypted Quarantine Vault:** Moves flagged files out of executable paths as masked `.spq` vault entries backed by crash-recoverable SQLite journals, SHA-256 verification on restore, and safe rename on filename collision.
- **5-Channel Update Center & Offline Bundles:** Verifies ShieldPlus releases, ClamAV engine versions, FreshClam virus definitions, ECDSA P-256 signed YARA bundles, and threat/vulnerability feeds, with anti-downgrade generation checks and rollback.
- **Windows Firewall, Network & DNS:** Reads and edits ShieldPlus-scoped Windows Firewall profiles/rules (`INetFwPolicy2`), displays active TCP/UDP endpoints (metadata only), applies local hosts/DNS filters, and pairs with an optional Manifest V3 browser extension (`extensions/shieldplus-browser`) without HTTPS MITM.
- **User-Mode Protection & Endpoint Integrity:** `ReadDirectoryChangesW` folder watcher, removable USB drive detection/scanning, scheduled scans, rapid-write behavioral alerts, SHA-256 + Authenticode host integrity baselines, alert-only synthetic canary markers, and a non-executing static PE parser.
- **Privacy & PC Maintenance:** Camera/microphone access audit, installed software CVE check, temp-file and optional Edge/Chrome HTTP cache/Recycle Bin cleanup (requiring explicit confirmation), storage analyzer, CPU/RAM/GPU telemetry, startup item toggle, multi-pass file shredder, and Windows Update status.

---

## Menu Screenshots

Every view queries the local Rust service over a per-user Windows Named Pipe (`\\.\pipe\ShieldPlusUser-<sid>-v<version>`):

<table>
  <tr>
    <td width="50%" valign="top">
      <strong>1. Dashboard</strong><br/>
      Live service connection health, one-click scan launchers, and status summaries.<br/><br/>
      <img src="docs/screenshots/01-dashboard.png" alt="ShieldPlus Dashboard" />
    </td>
    <td width="50%" valign="top">
      <strong>2. Protection</strong><br/>
      Folder monitoring, USB scan policy, ransomware heuristics, schedules, baselines, and canary setup.<br/><br/>
      <img src="docs/screenshots/02-protection.png" alt="ShieldPlus Protection" />
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <strong>3. Scan</strong><br/>
      Multi-job Quick/Full/Custom scans with Smart Cache, Quarantine, and Exclusions.<br/><br/>
      <img src="docs/screenshots/03-scan.png" alt="ShieldPlus Scan" />
    </td>
    <td width="50%" valign="top">
      <strong>4. Update Center</strong><br/>
      Five update channels plus signed offline bundle import and rollback.<br/><br/>
      <img src="docs/screenshots/04-updates.png" alt="ShieldPlus Update Center" />
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <strong>5. Firewall &amp; Web</strong><br/>
      Windows Firewall profiles, scoped app/port rules, active connections, and DNS filters.<br/><br/>
      <img src="docs/screenshots/05-firewall.png" alt="ShieldPlus Firewall" />
    </td>
    <td width="50%" valign="top">
      <strong>6. Privacy</strong><br/>
      Camera/mic access log, vulnerability inventory, Windows security posture, and parental rules.<br/><br/>
      <img src="docs/screenshots/06-privacy.png" alt="ShieldPlus Privacy" />
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <strong>7. Utilities</strong><br/>
      Cleanup workflow, storage usage tree, hardware metrics, startup toggle, shredder, and WUA check.<br/><br/>
      <img src="docs/screenshots/07-utilities.png" alt="ShieldPlus Utilities" />
    </td>
    <td width="50%" valign="top">
      <strong>8. Activity</strong><br/>
      Filterable security event timeline, saved scan reports, notifications, and path-redacted export.<br/><br/>
      <img src="docs/screenshots/08-activity.png" alt="ShieldPlus Activity" />
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <strong>9. Settings &amp; Local AI Assistant</strong><br/>
      Light/Dark theme switcher, English/Indonesian UI, redacted diagnostics, and local Ollama assistant.<br/><br/>
      <img src="docs/screenshots/09-settings-assistant.png" alt="ShieldPlus Settings and AI Assistant" width="88%" />
    </td>
  </tr>
</table>

---

## System Requirements

- **OS:** Windows 10 or Windows 11 (x86_64), Microsoft Edge WebView2 Runtime
- **Privileges:** Standard user for UI/reading; Windows Administrator UAC elevation for editing Windows Firewall rules, hosts sinkhole entries, and scanning protected system paths
- **Optional External Engines (Auto-Detected):**
  - [ClamAV](https://www.clamav.net/downloads) (`clamscan.exe`, `freshclam.exe`, and database folder in `C:\Program Files\ClamAV`, `D:\Antivirus\database`, or `engines\clamav\`)
  - [Ollama](https://ollama.com/) (`http://127.0.0.1:11434`) for local AI assistance

---

## Installation

Choose the package format that fits your workflow from the latest public release (**`v0.1.0-alpha.7`**):

| Package | When to Use It | Link |
|---|---|---|
| **Windows Installer (`.exe`)** *(Recommended)* | Adds Start Menu shortcuts and keeps your SQLite history & settings across updates | [**Download `ShieldPlus_0.1.0-alpha.7_x64-setup.exe`**](https://github.com/Adrian463588/ShieldPlus/releases/download/v0.1.0-alpha.7/ShieldPlus_0.1.0-alpha.7_x64-setup.exe) |
| **Portable Archive (`.zip`)** *(No installer)* | Extract to a folder and run `shieldplus-desktop.exe` directly | [**Download `ShieldPlus_0.1.0-alpha.7_x64-portable.zip`**](https://github.com/Adrian463588/ShieldPlus/releases/download/v0.1.0-alpha.7/ShieldPlus_0.1.0-alpha.7_x64-portable.zip) |
| **Checksums & SBOM** | Verify download SHA-256 digests (`SHA256SUMS.txt`) and inspect SPDX dependencies | [**View `v0.1.0-alpha.7` Release**](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.7) |

Always verify the file hash before running an unsigned alpha binary:

```powershell
Get-FileHash .\ShieldPlus_0.1.0-alpha.7_x64-setup.exe -Algorithm SHA256
# Compare output against SHA256SUMS.txt from the release page
```

### First-Run Guide

1. Launch **ShieldPlus** (`shieldplus-desktop.exe`) and approve the Windows UAC prompt if you plan to inspect system directories or modify Windows Firewall rules.
2. Check **Dashboard**. If the service badge says disconnected, click **Start protection service** — ShieldPlus starts the local session service over an isolated user-SID named pipe (`service.lock` prevents two instances from corrupting the same profile).
3. Keep Microsoft Defender and Windows Firewall turned on.

---

## How ShieldPlus Works

### Running a Scan & Interpreting Verdicts

Open **Scan → Run scan** (or use Dashboard shortcuts):

- **Quick scan** checks high-risk user locations (`Downloads`, `Desktop`, `Startup`, `Temp`).
- **Full scan** lets you select one or more mounted drives.
- **Custom scan** accepts picked files/folders or explicit absolute paths.

Enable **Skip unchanged clean files (Smart Cache)** to skip re-scanning files whose handle identity (`volume_serial:file_index`), size, timestamp, SHA-256, and rule generation match a previous verified clean pass.

ShieldPlus never defaults ambiguous results to green:

| Verdict | Meaning |
|---|---|
| **Clean** | Every active required engine (`YARA-X` and `ClamAV` when available) checked every target without skips or errors. |
| **Detected** | At least one engine flagged a matching rule or signature. Details list the file path, signature, and engine. |
| **Partial / Unknown** | One or more engines were unavailable (for instance ClamAV not installed), files were locked/larger than 64 MiB, or access was denied. Check the report's **Issues** list. |

### Quarantine, Exclusions & Recovery

When auto-quarantine is enabled or you click **Quarantine** on a finding, `shieldplus-service` writes an XOR-masked `.spq` vault file with a `SPVAULT1` header and embedded SHA-256 inside an atomic SQLite journal. Original files are removed only after the vault write flushes cleanly. On **Scan → Quarantine**, **Restore** verifies the decoded SHA-256 before moving files back (using safe suffix renaming on collisions), while **Delete** requires confirmation. Use **Scan → Exclusions** to exclude known safe fixtures with an audit reason.

### Real-Time Protection

Under **Protection**, **Folder monitoring** uses Win32 `ReadDirectoryChangesW` on your selected directories (defaulting to `Downloads` and `Desktop`) to scan written/renamed files against active YARA-X rules and detect rapid multi-file change bursts or changes to opt-in synthetic canary markers. Because this runs in user mode, it alerts and isolates after a file event occurs rather than blocking writes inside the Windows kernel before execution (`E06-F03` deferred).

### Local AI Assistant (Ollama)

Click **Assistant** in the bottom-right corner on any screen:

1. Install [Ollama](https://ollama.com/) and pull a local model such as `ollama pull gemma4:e2b`.
2. ShieldPlus connects only to loopback HTTP (`127.0.0.1:11434`, `localhost`, or `[::1]`) — remote endpoints are rejected to prevent SSRF (`E11-F07`).
3. Ask questions or issue requests in **English** or **Bahasa Indonesia** (e.g., *"Check last scan"*, *"Periksa status firewall"*, *"Preview cleanup"*).
4. Untrusted telemetry fields (file signatures, correlation summaries, paths) are sanitized against control bytes, bidirectional overrides, and prompt-override text before formatting (`sanitize_untrusted_text`). Every scan, update, or cleanup execution asks for explicit interactive confirmation; opt-in Ollama Cloud chat stays strictly read-only.

### Offline Functionality

ShieldPlus works without internet access: YARA-X rules, threat feeds, and CVE advisories are bundled and signed into the app, local scans never leave your disk, and **Scan → Definition updates → Signed offline update archive (`.zip`)** verifies ECDSA P-256 signatures, manifest expiration (`expiresAtUnixSeconds`), SHA-256 digests, and anti-downgrade generations offline before activation.

---

## Architecture Overview

```mermaid
flowchart LR
  subgraph UI["Unprivileged Desktop UI (React + Tauri v2)"]
    V[Views & Controls] --> IPC[Tauri Commands / Assistant Policy]
    AI[Ollama Loopback Client 127.0.0.1:11434] <--> IPC
  end

  subgraph SVC["ShieldPlus Service (Win32 SCM or User-SID Session)"]
    PIPE[Versioned Named Pipe + SID/PID Auth] --> OPS[Service Handlers]
    LOCK[service.lock Profile Lock] --> SQL[(SQLite Sole Writer)]
    OPS --> SQL
    OPS --> MON[ReadDirectoryChangesW + USB + Scheduler]
    OPS --> SCAN[YARA-X & Bounded ClamAV Worker]
    OPS --> Q[Quarantine Vault .spq]
    OPS --> WIN[Win32 Adapters: INetFwPolicy2, PE Trust, SetupAPI, WinHTTP]
  end

  IPC --> PIPE
```

**Technology stack:** Rust (`1.100.0`, workspace of 5 crates + Tauri shell), TypeScript (`6.0.3`), React (`19.3.1`), Vite (`8.4.0`), Tauri (`2.13.0`), SQLite (`rusqlite`), `yara-x`, `windows` crate (Win32 COM & Crypto APIs), and `vitest` / Playwright Edge for frontend verification.

**Privacy & Security Boundaries:** The React/Tauri frontend never writes SQLite directly or invokes shell commands. Sensitive Win32 APIs live exclusively inside `crates/shieldplus-windows`. Pipe messages carry typed `ServiceOperation` enums and derive caller identity (`PID`, `SID`, elevation) from the OS handle rather than payload fields. See [SECURITY.md](SECURITY.md), [docs/SECURITY.md](docs/SECURITY.md), and [docs/THREAT_MODEL.md](docs/THREAT_MODEL.md).

---

## Build From Source

### Prerequisites

- Windows 10 or Windows 11 x64 with Microsoft Edge WebView2 Runtime
- Rust toolchain matching [`rust-toolchain.toml`](rust-toolchain.toml) (`1.100.0`, `x86_64-pc-windows-msvc`, `rustfmt`, `clippy`)
- Visual Studio Build Tools (Desktop development with C++ + Windows 11 SDK) and NSIS (`makensis`)
- Node.js `24.11.0` (`npm`)

### Development, Testing & Release Build

```powershell
# 1. Install desktop dependencies (locked)
npm --prefix apps/desktop ci

# 2. Run Rust format, strict lint, and workspace tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

# 3. Run frontend checks and build bundle
npm --prefix apps/desktop run typecheck
npm --prefix apps/desktop run lint
npm --prefix apps/desktop run test
npm --prefix apps/desktop run build
npm --prefix apps/desktop audit --omit=dev

# 4. Run 96-state Edge accessibility & 100%-200% scaling verification
node scripts/verify-ui-accessibility.mjs

# 5. Launch desktop shell in dev mode
npm --prefix apps/desktop run tauri:dev

# 6. Build release executables, NSIS setup (.exe), portable .zip, checksums, and SPDX SBOM
.\scripts\build-release.ps1
node .\scripts\generate-sbom.mjs target/release-evidence
```

Build outputs land in `target\release\bundle\nsis\`, `target\release\bundle\portable\`, and `target\release-evidence\`. Optional ClamAV integration tests require a local database (`cargo test -p shieldplus-scanner --locked --test clamav_runtime -- --ignored`).

### Project Structure

```text
apps/desktop/                 React/TypeScript frontend (src/) & Tauri Rust shell + AI assistant (src-tauri/)
crates/shieldplus-contracts/  Shared typed IPC, scan, network, privacy, security intel, and AI DTOs
crates/shieldplus-scanner/    YARA-X engine, ClamAV runner, ECDSA bundle verifier, quarantine & pipeline
crates/shieldplus-service/    Win32 SCM / local-session pipe server, auth, monitors, schedulers & ops
crates/shieldplus-storage/    SQLite schema migrations (v1-v4), Smart Cache, journals & activity logs
crates/shieldplus-windows/    Isolated Win32 FFI adapters (pipes, ACLs, Firewall COM, WinHTTP, PE trust)
extensions/shieldplus-browser/ Optional Manifest V3 browser helper
resources/                    Bundled signed YARA rules & threat/vulnerability JSON feeds
scripts/                      Release builder, SBOM generator, NSIS lifecycle & Edge a11y QA scripts
docs/                         PRD, architecture, threat model, release runbook & requirements traceability
revisions/                    Immutable sprint acceptance & release evidence snapshots
```

---

## Troubleshooting & FAQ

- **Why does setup exit with code `3` when upgrading?**  
  An older `shieldplus-service.exe` is still running and holding installed files. Wait for active scans to finish, close ShieldPlus, stop the local service if still running, and re-run setup (`docs/RELEASE.md`).
- **Why did Windows prompt for UAC?**  
  Elevated access lets ShieldPlus manage Windows Firewall rules via `INetFwPolicy2` and read restricted directories. If declined, core scanning of user folders still works, while protected folders report access denied truthfully.
- **Why does a scan say `Unknown` instead of `Clean`?**  
  If ClamAV is absent, a file exceeds the 64 MiB limit, or Windows blocks access to a locked file, ShieldPlus reports `Unknown` or `Partial` instead of hiding skipped items.
- **Where is the local AI model running?**  
  Entirely on your machine via `http://127.0.0.1:11434` (`Ollama`). Make sure `ollama serve` is running and a model is pulled (`ollama pull gemma4:e2b`), then click **Refresh** in **Settings → AI Assistant**.
- **What are the current known limitations?**  
  Release binaries remain unsigned pending EV Authenticode code signing (`E14-F05`), there is no kernel minifilter driver (`E06-F03`), and native Windows Narrator/NVDA screen-reader plus OS DPI display verification require interactive human sign-off (`S13R-F09`).

---

## Contributing, Security & License

- **Contributing:** Read [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`AGENTS.md`](AGENTS.md) before opening a pull request. Keep PRs focused, tied to requirement IDs in [`docs/REQUIREMENTS_TRACEABILITY.md`](docs/REQUIREMENTS_TRACEABILITY.md), and backed by real command output.
- **Reporting Vulnerabilities:** Use GitHub **Security → Advisories** as described in [`SECURITY.md`](SECURITY.md). Never upload private malware samples, keys, or personal paths.
- **License & Documentation Links:** Source code is licensed under [GNU GPL v3.0 or later](LICENSE); third-party Rust/npm crates and optional engines keep their respective licenses (`target/release-evidence/LICENSE-THIRD-PARTY.md`). See [`CHANGELOG.md`](CHANGELOG.md), [`docs/USER_GUIDE.md`](docs/USER_GUIDE.md), [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md), [`docs/RELEASE.md`](docs/RELEASE.md), and [`revisions/Revision_22/ACCEPTANCE.md`](revisions/Revision_22/ACCEPTANCE.md).
