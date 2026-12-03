<div align="center">

# ShieldPlus

**Local-first, open-source Windows 11 security suite built with Rust, Tauri v2, and React.**

[![Foundation CI](https://github.com/Adrian463588/ShieldPlus/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Adrian463588/ShieldPlus/actions/workflows/ci.yml)
[![Release v0.1.0-alpha.7](https://img.shields.io/badge/release-v0.1.0--alpha.7-blue.svg)](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.7)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20x64-0078D4.svg)](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.7)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-green.svg)](LICENSE)

</div>

---

## Download & Quick Start (`v0.1.0-alpha.7`)

Choose one of two ready-to-run downloads (Windows 10/11 x64 with Microsoft Edge WebView2 Runtime):

| Package | Best For | Direct Download |
|---|---|---|
| **Windows Installer (`.exe`)** *(Recommended)* | Installs Start Menu / Desktop shortcuts and keeps data across updates | [**Download `ShieldPlus_0.1.0-alpha.7_x64-setup.exe`**](https://github.com/Adrian463588/ShieldPlus/releases/download/v0.1.0-alpha.7/ShieldPlus_0.1.0-alpha.7_x64-setup.exe) |
| **Portable Bundle (`.zip`)** *(Zero install)* | Extract to any folder and run directly without setup | [**Download `ShieldPlus_0.1.0-alpha.7_x64-portable.zip`**](https://github.com/Adrian463588/ShieldPlus/releases/download/v0.1.0-alpha.7/ShieldPlus_0.1.0-alpha.7_x64-portable.zip) |
| **Release Notes & SHA-256 Checksums** | Verify file integrity (`SHA256SUMS.txt` & SPDX SBOM) | [**View `v0.1.0-alpha.7` Release**](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.7) |

### 3-Step Usage
1. **Download & Launch**: Run `ShieldPlus_0.1.0-alpha.7_x64-setup.exe` (or extract the `.zip` and open `shieldplus-desktop.exe`).
2. **Approve Administrator UAC**: Accept the Windows UAC prompt so ShieldPlus can inspect protected directories, Windows Firewall profiles/rules, and service diagnostics. *(Because alpha builds are unsigned pending EV Authenticode signing `E14-F05`, Windows SmartScreen may ask you to click **More info -> Run anyway**.)*
3. **Start Scanning**: Built-in **YARA-X** rules work offline immediately — click **Quick scan**, **Full scan**, or **Custom scan** from Dashboard/Scan. Keep Microsoft Defender, UAC, Secure Boot, and Windows Firewall enabled (ShieldPlus works alongside them, never disables them).

### Optional Add-Ons (Auto-Detected When Installed)
- **ClamAV / FreshClam**: Install [ClamAV](https://www.clamav.net/downloads) (or place binaries in `engines\clamav\`). ShieldPlus auto-detects `clamscan.exe`, `freshclam.exe`, and `freshclam.conf` database directories cleanly.
- **Local AI Security Assistant (Ollama)**: Install [Ollama](https://ollama.com/) and pull a local model such as `ollama pull gemma4:e2b`. ShieldPlus connects only over loopback `127.0.0.1:11434`, prewarms the selected model in the background, and gates all security actions behind explicit user confirmation.

---

## Menu Screenshots

Every view connects to the restricted local Rust backend service (`shieldplus-service.exe`) over a version-isolated Windows Named Pipe:

<table>
  <tr>
    <td width="50%">
      <strong>1. Dashboard</strong> — Protection health summary, 1-click Quick / Full / Custom scans, and module status.<br/>
      <img src="docs/screenshots/01-dashboard.png" alt="ShieldPlus Dashboard" />
    </td>
    <td width="50%">
      <strong>2. Protection</strong> — User-space folder watcher, USB scanning, ransomware canary/baselines, schedules, and power profiles.<br/>
      <img src="docs/screenshots/02-protection.png" alt="ShieldPlus Protection" />
    </td>
  </tr>
  <tr>
    <td width="50%">
      <strong>3. Scan (Quick / Full / Custom)</strong> — Up to 4 concurrent scans, Smart Cache, Quarantine, and Exclusions.<br/>
      <img src="docs/screenshots/03-scan.png" alt="ShieldPlus Scan" />
    </td>
    <td width="50%">
      <strong>4. Update Center</strong> — 5-channel verification & updates (App, ClamAV engine, Virus definitions, YARA rules, Threat feed).<br/>
      <img src="docs/screenshots/04-updates.png" alt="ShieldPlus Update Center" />
    </td>
  </tr>
  <tr>
    <td width="50%">
      <strong>5. Firewall & Web Protection</strong> — Scoped Windows Firewall profile/rule controls (`INetFwPolicy2`), live connections, and DNS sinkhole.<br/>
      <img src="docs/screenshots/05-firewall.png" alt="ShieldPlus Firewall" />
    </td>
    <td width="50%">
      <strong>6. Privacy</strong> — Windows camera & microphone permission history, browser extension status, CVE checks, and parental DNS policy.<br/>
      <img src="docs/screenshots/06-privacy.png" alt="ShieldPlus Privacy" />
    </td>
  </tr>
  <tr>
    <td width="50%">
      <strong>7. Utilities</strong> — Temp/Recycle Bin cleanup, storage analyzer, hardware telemetry, startup manager, shredder, and Windows Updates.<br/>
      <img src="docs/screenshots/07-utilities.png" alt="ShieldPlus Utilities" />
    </td>
    <td width="50%">
      <strong>8. Activity</strong> — Persisted security audit events, scan history archive, notifications, and path-redacted exports.<br/>
      <img src="docs/screenshots/08-activity.png" alt="ShieldPlus Activity" />
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <strong>9. Settings & Local AI Assistant (Ollama)</strong> — Light/Dark themes, EN/ID UI localization, runtime diagnostics, and local AI copilot.<br/>
      <img src="docs/screenshots/09-settings-assistant.png" alt="ShieldPlus Settings and AI Assistant" width="85%" />
    </td>
  </tr>
</table>

---

## Core Capabilities

- **Fast Multi-Engine Scanning**: Native **YARA-X** ruleset bundled offline + optional **ClamAV/FreshClam**, single-pass reparse-safe traversal, `15,000`-file ClamAV batching with live DB-load heartbeats, transactional SQLite Smart Cache, pause/resume/cancel, quarantine vault with conflict policies, and up to `4` concurrent scan jobs (`MAX_CONCURRENT_SCANS = 4`).
- **Windows-Native Security Controls**: Direct Windows Firewall COM (`INetFwPolicy2`) profile/rule scoping (`Domain`, `Private`, `Public`, wildcard or executable rules, port/protocol filters, rollback), `ReadDirectoryChangesW` folder monitoring, removable drive scan policies, Authenticode + SHA-256 integrity baselines, canary folders, and bounded PE inspection.
- **Privacy & System Utilities**: Camera/microphone usage audit, hosts/DNS blocklist sinkhole, Manifest V3 browser helper (`extensions/shieldplus-browser`), storage analyzer, hardware/DXGI metrics, reversible startup toggles, multi-pass shredder, and verified cleanup.
- **Honest Limitations (`AGENTS.md` §3/§8)**: Binaries remain unsigned pending EV Authenticode signing (`E14-F05`), folder monitoring is user-space event-based rather than kernel minifilter blocking (`E06-F03` deferred), and elevated Windows controls rely on Administrator UAC.

---

## Build From Source

### Prerequisites
- Windows 10/11 x64 with Microsoft Edge WebView2 Runtime
- Rust toolchain matching [`rust-toolchain.toml`](rust-toolchain.toml) (`x86_64-pc-windows-msvc`, `rustfmt`, `clippy`)
- Visual Studio Build Tools (C++ workload + Windows SDK) & NSIS (auto-detected by Tauri CLI)
- Node.js 24 (`npm`)

### Test & Package Locally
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

Build outputs are generated in:
- `target\release\bundle\nsis\ShieldPlus_0.1.0-alpha.7_x64-setup.exe`
- `target\release\bundle\portable\ShieldPlus_0.1.0-alpha.7_x64-portable.zip`
- `target\release\shieldplus-desktop.exe` and `target\release\shieldplus-service.exe`
- `target\release-evidence\SHA256SUMS.txt` and `target\release-evidence\sbom-spdx.json`

---

## Documentation & Security

- [Security Policy](SECURITY.md) · [Threat Model](docs/THREAT_MODEL.md) · [Architecture](docs/ARCHITECTURE.md)
- [User Guide](docs/USER_GUIDE.md) · [Build & Release Guide](docs/RELEASE.md) · [Requirements Traceability](docs/REQUIREMENTS_TRACEABILITY.md)

## License

Licensed under [GNU GPL v3.0 or later](LICENSE). Third-party Rust crates, npm dependencies, and optional external engines retain their own licenses documented in generated SPDX / notice inventories (`scripts/generate-sbom.mjs`).
