# Revision 15 — Release & Maintenance Handoff (`v0.1.0-alpha.3`)

## Summary of Changes Shipped in Sprint 13

1. **Multi-Scan & Real-Time Pipeline (`BUG-001`–`BUG-004`)**:
   - Concurrent up-to-3 scan queue in `shieldplus-service`, drive enumeration via Win32 (`GetLogicalDriveStringsW`), single-pass SHA-256 + YARA-X discovery/scan progress (`Preparing` -> `Running`), auto-quarantine counters before report persistence, and `450ms` + Tauri `shieldplus://scan-finished` frontend reconciliation.
   - Fix for release-mode `clamav.rs` `use std::env` compilation (`#[cfg(debug_assertions)]` removed) enabling `clamscan.exe` + `freshclam.conf` `DatabaseDirectory` discovery in release builds.
2. **5-Channel Update Center (`BUG-005`–`BUG-006`)**:
   - Added OS-TLS WinHTTP client in `shieldplus-windows` restricted to GitHub allowlisted hosts, SQLite v4 `update_channel_state`, live checks against `Adrian463588/ShieldPlus` & `Cisco-Talos/clamav`, SHA-256 staged `.exe` installer confirmation dialog, and offline `.zip` bundle import via native file picker.
3. **Scoped Cleanup Workflow & UI Polish (`BUG-007`–`BUG-008`)**:
   - Replaced preview-only Cleanup with `Analyze -> Category Checkboxes -> Clean -> Confirmation <dialog> -> Results` preserving token integrity checks, alongside Light/Dark + EN/ID Clean Crayon v2 refinements.
4. **Release Artifacts (`0.1.0-alpha.3`)**:
   - Local release artifacts generated and checksummed under `target\release-alpha3\release\bundle\` (`ShieldPlus_0.1.0-alpha.3_x64-setup.exe` and `ShieldPlus_0.1.0-alpha.3_x64-portable.zip`), accompanied by `revisions/Revision_15/evidence/SHA256SUMS.txt` and `sbom-spdx.json`.

## Next Release Maintainer Actions

- Follow GitHub PR/CI merge + tag `v0.1.0-alpha.3` flow (`release.yml`) to attach CI-built setup `.exe`, portable `.zip`, checksums, and SBOM to GitHub Releases.
- Track `E14-F05` EV code signing when an Authenticode certificate/HSM is provisioned.
- Next optional cleanup milestone: archive `openspec/changes/sprint-13-functional-reliability-release` once GitHub Actions CI & `v0.1.0-alpha.3` release workflow complete cleanly.
