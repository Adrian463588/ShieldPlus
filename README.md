<p align="center">
  <img src="docs/screenshots/banner.jpg" alt="ShieldPlus — Local-First Windows Security Suite" width="100%" />
</p>

<div align="center">

**An open-source, local-first Windows 10/11 antivirus & security suite built with Rust, Tauri v2, and React.**  
Runs **alongside** Microsoft Defender and Windows Firewall — no account, no VPN, and no mandatory cloud uploads.

[![Foundation CI](https://github.com/Adrian463588/ShieldPlus/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Adrian463588/ShieldPlus/actions/workflows/ci.yml)
[![Release v0.1.0-alpha.7](https://img.shields.io/badge/release-v0.1.0--alpha.7-blue.svg)](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.7)
[![Windows 10/11 x64](https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D4.svg)](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.7)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-green.svg)](LICENSE)

[Download (`v0.1.0-alpha.7`)](#-download--quick-start) · [Menu Screenshots](#-menu-screenshots) · [Features](#-what-shieldplus-includes) · [FAQ](#-quick-faq) · [Build From Source](#-build-from-source)

</div>

---

## Download & Quick Start

The published download is `v0.1.0-alpha.7`. The `0.1.0-alpha.8` candidate adds engine details to scan reports, safer canary alerts, feed expiration checks, Activity `canary`/`integrity` timeline filters, grounded AI evidence summaries, and an installer guard for an active background service. See [Sprint 13 acceptance](revisions/Revision_20/ACCEPTANCE.md) and [candidate release checks](revisions/Revision_21/ACCEPTANCE.md).

Pick whichever package fits how you prefer to run Windows apps (requires Windows 10 or 11 x64):

| Option | Who It Is For | Direct Link |
|---|---|---|
| **Windows Installer (`.exe`)** *(Recommended)* | Installs Start Menu & Desktop shortcuts and preserves settings on future updates | [**Download `ShieldPlus_0.1.0-alpha.7_x64-setup.exe`**](https://github.com/Adrian463588/ShieldPlus/releases/download/v0.1.0-alpha.7/ShieldPlus_0.1.0-alpha.7_x64-setup.exe) |
| **Portable Bundle (`.zip`)** *(No install)* | Extract into any folder and double-click `shieldplus-desktop.exe` | [**Download `ShieldPlus_0.1.0-alpha.7_x64-portable.zip`**](https://github.com/Adrian463588/ShieldPlus/releases/download/v0.1.0-alpha.7/ShieldPlus_0.1.0-alpha.7_x64-portable.zip) |
| **Release Checksums & Notes** | SHA-256 checksums (`SHA256SUMS.txt`) and SPDX software bill of materials | [**Open `v0.1.0-alpha.7` Release Page**](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.7) |

### Get Running in 3 Simple Steps
1. **Download & Open**: Run `ShieldPlus_0.1.0-alpha.7_x64-setup.exe` (or extract the `.zip` and launch `shieldplus-desktop.exe`).
   > Alpha.7 is unsigned. Check the download against `SHA256SUMS.txt` and follow your Windows security policy.
2. **Approve Administrator UAC**: Click **Yes** on the Windows prompt so ShieldPlus can inspect protected system folders and manage Windows Firewall rules safely.
3. **Click Quick Scan**: ShieldPlus ships with built-in **YARA-X** rules offline — no setup required. Leave Microsoft Defender, UAC, Secure Boot, and Windows Firewall enabled; ShieldPlus complements them rather than turning them off.

### Optional Enhancements (Auto-Detected)
- **ClamAV & FreshClam (Dual-Engine Scanning)**: If you install [ClamAV](https://www.clamav.net/downloads) (or place its binaries in `engines\clamav\`), ShieldPlus automatically detects `clamscan.exe`, `freshclam.exe`, and your signature database directory.
- **Local AI Security Assistant (Ollama)**: If you install [Ollama](https://ollama.com/) and pull a local model (for example `ollama pull gemma4:e2b`), ShieldPlus connects locally over `127.0.0.1:11434`, warms the model in the background, and asks for your explicit confirmation before running any security action.

---

## Menu Screenshots

Every view communicates with the local Rust protection service (`shieldplus-service.exe`) over a per-user Windows Named Pipe:

<table>
  <tr>
    <td width="50%" valign="top">
      <strong>1. Dashboard</strong><br/>
      At-a-glance system status, 1-click Quick / Full / Custom scans, and active protection toggles.<br/><br/>
      <img src="docs/screenshots/01-dashboard.png" alt="ShieldPlus Dashboard" />
    </td>
    <td width="50%" valign="top">
      <strong>2. Protection</strong><br/>
      Real-time folder monitoring, USB drive scan rules, integrity baselines, schedules, and power profiles.<br/><br/>
      <img src="docs/screenshots/02-protection.png" alt="ShieldPlus Protection" />
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <strong>3. Scan (Quick / Full / Custom)</strong><br/>
      Run up to 4 scans concurrently with Smart Cache, live file counters, Quarantine, and Exclusions.<br/><br/>
      <img src="docs/screenshots/03-scan.png" alt="ShieldPlus Scan" />
    </td>
    <td width="50%" valign="top">
      <strong>4. Update Center</strong><br/>
      5-channel updater verifying App version, ClamAV engine, virus definitions, YARA rules, and Threat Intel.<br/><br/>
      <img src="docs/screenshots/04-updates.png" alt="ShieldPlus Update Center" />
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <strong>5. Firewall & Web Protection</strong><br/>
      Inspect Windows Firewall profiles (`Domain`, `Private`, `Public`), manage rules, view live connections, and configure DNS blocking.<br/><br/>
      <img src="docs/screenshots/05-firewall.png" alt="ShieldPlus Firewall" />
    </td>
    <td width="50%" valign="top">
      <strong>6. Privacy</strong><br/>
      Audit which apps accessed your camera or microphone, check software CVE risks, and manage parental DNS rules.<br/><br/>
      <img src="docs/screenshots/06-privacy.png" alt="ShieldPlus Privacy" />
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <strong>7. Utilities</strong><br/>
      Clean temp files & Recycle Bin safely, analyze storage usage, check CPU/RAM/GPU metrics, manage startup items, and shred files.<br/><br/>
      <img src="docs/screenshots/07-utilities.png" alt="ShieldPlus Utilities" />
    </td>
    <td width="50%" valign="top">
      <strong>8. Activity</strong><br/>
      Browse security logs, past scan reports, alerts, and export path-redacted reports for troubleshooting.<br/><br/>
      <img src="docs/screenshots/08-activity.png" alt="ShieldPlus Activity" />
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <strong>9. Settings & Local AI Assistant (Ollama)</strong><br/>
      Switch Light/Dark themes and English/Indonesian UI, view diagnostics, and ask the local Security Copilot to explain issues or prepare safe actions.<br/><br/>
      <img src="docs/screenshots/09-settings-assistant.png" alt="ShieldPlus Settings and AI Assistant" width="88%" />
    </td>
  </tr>
</table>

---

## What ShieldPlus Includes

- **Fast Multi-Engine Scanning**: Built-in **YARA-X** ruleset + auto-detected **ClamAV/FreshClam**, reparse/symlink-safe single-pass traversal, `15,000`-file ClamAV batching with database-load heartbeats, transactional SQLite Smart Cache, pause/resume/cancel controls, encrypted quarantine vault, and up to **4 concurrent scan jobs**.
- **Native Windows Controls**: Direct Windows Firewall COM (`INetFwPolicy2`) profile and rule management with rollback, `ReadDirectoryChangesW` folder watching, USB insertion alerts/scans, SHA-256 + Authenticode integrity baselines, and alert-only canary files.
- **Privacy & PC Maintenance**: Camera/microphone permission timeline, hosts/DNS domain filter, optional Manifest V3 browser helper (`extensions/shieldplus-browser`), storage analyzer, hardware/DXGI metrics, reversible startup manager, multi-pass file shredder, and verified temp/Recycle Bin cleanup.
- **Honest Transparency**: Reports `Unknown` / `Partial` / `Unsupported` accurately whenever files are locked, `>64 MiB`, or an optional engine is missing — never fakes `Clean`.

---

## Quick FAQ

- **Do I need to turn off Microsoft Defender or Windows Firewall?**  
  No. Keep both enabled — ShieldPlus is engineered to complement built-in Windows security rather than disable it.
- **Why does Windows ask for Administrator permissions (`UAC`)?**  
  Applying Windows Firewall rules (`INetFwPolicy2`), auditing protected directories, and reading system-wide diagnostics require Administrator privileges.
- **Does ShieldPlus send my files or activity to the cloud?**  
  No. YARA-X and ClamAV run locally, update checks use official GitHub Releases / FreshClam only when requested, and the AI Assistant talks strictly to local Ollama (`127.0.0.1:11434`) unless you opt in to Ollama Cloud chat.

> **Current Alpha Boundaries:** Binaries remain unsigned pending EV Authenticode code signing (`E14-F05`), and real-time folder monitoring runs in user space rather than as a kernel minifilter driver (`E06-F03` deferred).

---

## Build From Source

### Requirements
- Windows 10/11 x64 with Microsoft Edge WebView2 Runtime
- Rust toolchain matching [`rust-toolchain.toml`](rust-toolchain.toml) (`x86_64-pc-windows-msvc`, `rustfmt`, `clippy`)
- Visual Studio Build Tools (Desktop C++ workload + Windows SDK) & NSIS
- Node.js 24 (`npm`)

### Test & Build Commands
```powershell
npm --prefix apps/desktop ci
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
npm --prefix apps/desktop run typecheck
npm --prefix apps/desktop run lint
npm --prefix apps/desktop run test

# Build release executables, NSIS installer (.exe), portable bundle (.zip), and SHA-256 checksums:
.\scripts\build-release.ps1
node .\scripts\generate-sbom.mjs target/release-evidence
```

Outputs are created at:
- `target\release\bundle\nsis\ShieldPlus_0.1.0-alpha.8_x64-setup.exe`
- `target\release\bundle\portable\ShieldPlus_0.1.0-alpha.8_x64-portable.zip`
- `target\release\shieldplus-desktop.exe` and `target\release\shieldplus-service.exe`
- `target\release-evidence\SHA256SUMS.txt` and `target\release-evidence\sbom-spdx.json`

---

## Documentation & License

- [Security Policy](SECURITY.md) · [Threat Model](docs/THREAT_MODEL.md) · [Architecture](docs/ARCHITECTURE.md)
- [User Guide](docs/USER_GUIDE.md) · [Build & Release Guide](docs/RELEASE.md) · [Requirements Traceability](docs/REQUIREMENTS_TRACEABILITY.md)
- Licensed under [GNU GPL v3.0 or later](LICENSE). Third-party crates, npm packages, and optional engines retain their respective licenses (`scripts/generate-sbom.mjs`).
