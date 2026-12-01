# Revision 13 — Sprint 0–7 Integration & Clean Crayon v2 Release Candidate

Revision 13 consolidates the Sprint 0–7 implementation across the local-first ShieldPlus workspace on Windows 11 x64 (OS Build 26300), connecting the unprivileged Tauri desktop client (`apps/desktop`) to the service host (`crates/shieldplus-service`) over authenticated Win32 named pipes while keeping Microsoft Defender, UAC, Secure Boot, HVCI, and existing Windows Firewall policies intact.

## Scope & Feature IDs Covered
- **Sprint 0 (`FND-01`–`FND-07`)**: Requirements traceability refresh, Clean Crayon v2 design tokens & FigCraft source (`design/clean-crayon-v2.figcraft`), locked dependencies, SPDX-2.3 SBOM, and third-party license ledger.
- **Sprint 1 (`E00`–`E03`)**: Unprivileged desktop-to-service IPC, ClamAV + YARA-X dual-engine scanning (Quick, Full, Custom, Smart Cache, Pause/Resume/Cancel, immutable terminal reports), non-executable `SPVAULT1` quarantine with SQLite journal recovery, exclusions with optimistic revision guards, FreshClam staged signature updates, and ECDSA P-256 verified offline `.zip` rule/feed bundles (`E03-F03` app self-updater/Authenticode gated).
- **Sprint 2 (`E04`)**: SCM + `--local-session` service modes, continuous `ReadDirectoryChangesW` directory monitoring with overflow recovery, USB `DriveType` detection, missed-run-safe scan scheduling, and `Balanced` / `Quiet` / `Gaming` profiles (`E04-F02` physical USB unplug fixture & `E04-F03` VM DST soak open).
- **Sprint 3 (`E05`)**: Windows Firewall / WFP rule management with fail-closed non-admin authorization (`E05-F01` elevated apply gated), live `GetExtendedTcpTable` / `GetExtendedUdpTable` socket monitor, local DNS & hosts policy (`E05-F03` elevated sinkhole gated), and Manifest V3 `declarativeNetRequest` browser extension (`extensions/shieldplus-browser/`, zero HTTPS MITM).
- **Sprint 4 (`E06`)**: User-mode ransomware rapid-modification burst detection (`service_integration`), startup/persistence inspection, authorized remediation (`E06-F03` signed kernel minifilter `BLOCKED`).
- **Sprint 5 (`E07`)**: Real Windows Privacy ConsentStore camera/microphone telemetry, local parental domain filtering, signed CVE software inventory matching against Windows uninstall registry (`vuln-advisories.json`), and read-only OS mitigation inspection (`SecureBoot`, `HVCI`, `Defender`, `DEP`, `ASLR`, `CFG`).
- **Sprint 6 (`E08`)**: Preview-before-delete cleanup optimizer (file-identity staleness checks), bounded storage analyzer, reversible Windows Run startup manager, disposable-fixture shredder with SSD TRIM disclosure, read-only Windows Update Agent COM queries, and PnP signed driver inventory.
- **Sprint 7 (`E09`)**: Correlated SQLite activity history & non-promotional notifications, revision-checked settings, SPDX-2.3 SBOM (`657` packages), third-party license notices, release SHA-256 checksums, Clean Crayon v2 UI, user documentation ([USER_GUIDE.md](../../docs/USER_GUIDE.md)), and NSIS setup packaging.

## Change Log
- `crates/shieldplus-contracts`: Added typed IPC, protection, network, privacy, and utilities contracts + serialization compatibility tests.
- `crates/shieldplus-windows`: Added authenticated Win32 named-pipe server/client with `wait_pipe_client` / `bind_pipe_instance` pre-binding and Win32 filesystem, network table, Privacy ConsentStore, WUA COM, SetupAPI driver, startup, shredder/TRIM, and OS mitigation adapters.
- `crates/shieldplus-storage`: Added versioned SQLite schema v2 migration, atomic quarantine journal, smart cache, exclusions, schedules, activity logs, notifications, settings concurrency revisions, and generation rollback tracking.
- `crates/shieldplus-scanner`: Integrated YARA-X ruleset compilation, ClamAV CLI & FreshClam discovery/execution, ECDSA P-256 bundle verification (`zip` zip-slip/zip-bomb checks), `SPVAULT1` vault, and concurrent scan pipeline.
- `crates/shieldplus-service`: Added SCM dispatcher + `--local-session` console host, caller SID/admin authorization, background filesystem/schedule monitors, and IPC handlers across Sprints 1–7.
- `apps/desktop`: Removed direct SQLite/scanner access from UI crate (`pipe_client.rs` IPC only), implemented tray menu/close-to-tray + `--scan-target` CLI, refined Clean Crayon v2 across 8 focused navigation views, added `tauri:release` NSIS packaging keeping `tauri:foundation` intact for CI.
- `resources/`, `extensions/`, `scripts/`, `docs/`, `design/`: Added signed initial YARA-X rule bundle & threat/CVE feeds, MV3 browser extension, SBOM/release scripts, `USER_GUIDE.md`, and `clean-crayon-v2.figcraft` (`100.0` audit score).

## Revision Artifacts
- [TOOLCHAIN.md](TOOLCHAIN.md) · [TEST_RESULTS.md](TEST_RESULTS.md) · [SECURITY_REVIEW.md](SECURITY_REVIEW.md) · [ACCEPTANCE.md](ACCEPTANCE.md) · [HANDOFF.md](HANDOFF.md)
- Evidence: [SHA256SUMS.txt](evidence/SHA256SUMS.txt) · [sbom-spdx.json](evidence/sbom-spdx.json) · [LICENSE-THIRD-PARTY.md](evidence/LICENSE-THIRD-PARTY.md) · [native-runtime-metrics.txt](evidence/native-runtime-metrics.txt) · [screenshots](evidence/screenshots/dashboard-desktop-1440.png)
