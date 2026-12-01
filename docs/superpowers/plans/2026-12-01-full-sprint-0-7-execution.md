# ShieldPlus Full Sprint Execution Plan (Sprint 0–7)

> **Execution mode:** Continuous spec-driven execution across Sprints 0–7 (`FND-01`–`FND-07`, `E00`–`E09`).
> **Goal:** Complete all achievable Windows 11 x64 user-mode, Windows service, scanner, network, behavioral, privacy/vulnerability, utility, Clean Crayon UI, hardening, and NSIS/MSI release build requirements while truthfully marking hardware/credential-gated items (`E06-F03` signed kernel driver, Authenticode EV signing, independent third-party AV lab) as `BLOCKED` where prerequisites do not exist.

## Global Constraints
- Preserve Microsoft Defender, Windows Firewall, UAC, Secure Boot, and HVCI; never disable OS security controls to force tests to pass.
- Keep `unsafe_code = "forbid"` in all crates except audited Win32 FFI adapters inside `crates/shieldplus-windows` (`#![deny(unsafe_code)]`).
- Tauri WebView stays unprivileged (`core:default` + tray only); `shieldplus-service` owns SQLite writes, scanner orchestration, quarantine vault, update activation, monitors, and system mutations via authenticated Windows named pipes (`PIPE_REJECT_REMOTE_CLIENTS`, OS token/SID caller checks, max 1 MiB frames).
- Maintain honest status reporting (`Unknown`, `Unsupported`, `Degraded`, `Not connected`) — never fabricate green health or fake scan progress.
- Apply **Clean Crayon Design** (`Target desain akhir ShieldPlus`) with 8 primary sidebar destinations (`Dashboard`, `Protection`, `Scan`, `Firewall`, `Privacy`, `Utilities`, `Activity`, `Settings`), plain-language copy, zero AI slop, WCAG 2.2 AA contrast, keyboard navigation, and 100–200% DPI responsiveness.

## Execution Waves
1. **Wave 1 — Foundation, Contracts & Win32 Adapter (`FND-04`, `E00`, IPC & FFI)**
   - Create `crates/shieldplus-windows` (pipe DACL + caller token/SID, reparse/file-identity/media seek-penalty, `ReadDirectoryChangesW`/removable volume helpers, IP Helper TCP/UDP + process identity, Windows Firewall COM owned rules, Startup/CapabilityAccess/Software/Mitigation read-only queries, WUA COM & SetupAPI inventory, power/fullscreen status).
   - Expand `crates/shieldplus-contracts` with typed IPC envelopes (`PipeRequest`/`PipeResponse`/`PipeEvent`) and full Sprint 1–7 domain DTOs.
   - Update FigCraft / design specs (`design/specs/clean-crayon-v2.md` + `design/tokens.json`) to match the 8-section target design.
2. **Wave 2 — Storage & Core Antivirus (`E01`, `E02`, `E03`)**
   - Create `crates/shieldplus-storage` (versioned SQLite migrations v1->v2 with `quarantine`, `action_journal`, `exclusion`, `engine_generation`, `smart_cache`, `schedule`, `firewall_rule`, `connection_event`, `dns_rule`, `parental_rule`, `behavioral_alert`, `maintenance_job`, `event`, `notification`, `settings`).
   - Upgrade `crates/shieldplus-scanner` (trusted release+debug ClamAV/FreshClam discovery, real YARA-X active rule bundle scanning, safe bounded traversal for Quick/Full/Custom/Smart scans, SHA-256 + file identity cache, ECDSA-P256 + SHA-256 signed bundle/offline-import verifier, quarantine vault journal & recovery).
3. **Wave 3 — Service, Continuous Monitoring, Firewall/Web & Behavioral (`E00`, `E04`, `E05`, `E06`)**
   - Upgrade `crates/shieldplus-service` (SCM + `--local-session` + `--pipe-name` test mode, authenticated pipe server, scan coordinator, quarantine manager, FreshClam/rule updater, `notify`/Win32 filesystem watcher with overflow reconciliation, USB arrival/removal auto-scan, DST-safe persistent scheduler, resource profiles, Firewall/Network/DNS/Parental engine, WebExtensions MV3 browser companion under `extensions/shieldplus-browser/`, behavioral ransomware/cryptomining/persistence engine, explicit `E06-F03` blocked gate).
4. **Wave 4 — Privacy, Vulnerabilities, Utilities & Desktop Tray (`E07`, `E08`, `E09`)**
   - Implement privacy/camera-mic telemetry, local CVE/advisory vulnerability matcher, exploit mitigation audit, temp cleanup preview/execution, bounded storage analyzer, reversible startup manager, HDD/SSD-aware file shredder, WUA Windows Update & SetupAPI driver inventory.
   - Refactor `apps/desktop/src-tauri` to proxy typed commands via authenticated named pipe, add system tray (`tray-icon`), close-to-tray, Explorer `--scan-target` handling, and sidecar packaging of `shieldplus-service.exe`.
5. **Wave 5 — Clean Crayon UI, QA, Hardening & Release Build (`E09`, `Revision_13`)**
   - Rebuild `apps/desktop/src` around the 8-section Clean Crayon Design matching `Target desain akhir ShieldPlus`.
   - Run TDD tests (`cargo fmt`, `cargo clippy`, `cargo test`, `vitest`, `tsc`, `eslint`, Playwright responsive/a11y/anti-slop screenshots, real native `.exe` + ClamAV + YARA-X checks, NSIS installer build + checksums + SBOM + licenses).
   - Record complete evidence in `revisions/Revision_13/`, update `docs/REQUIREMENTS_TRACEABILITY.md`, push branch, open PR, verify CI (`rust`, `service`, `desktop`), and merge when green.
