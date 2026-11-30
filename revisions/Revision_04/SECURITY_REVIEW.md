# Security review

Status: **BLOCKED / limited code review completed**. An independent read-only scanner review identified four issues; a follow-up confirmed stderr retention on unexpected exits, empty-scope reporting, unset/relative target reporting, and bounded probe behavior are corrected. No new critical verdict defect was identified. The evidence and review limits are recorded in `evidence/security-audit/scanner-review.md`. This does not constitute a full product security audit. The reviewer noted that stderr accompanying expected ClamAV exit codes 0 or 1 is still ignored.

## Current findings

- ClamAV executable is under `C:\Program Files\ClamAV`; no registry `DataDir` was found. A local wrapper passes `D:\Antivirus\database`; production code must not invoke the `.cmd` wrapper.
- The loaded ClamAV database is stale. `sigtool --info daily.cld` reports signature version 28096, build 2026-08-18, and warns it is older than 7 days. A no-detection scan with these definitions cannot produce a current `Clean` verdict.
- No verified YARA rule generation exists. Test rule is benign and test-only.
- No Windows service, authenticated pipe, worker isolation, quarantine, or destructive operation exists.
- YARA-X 1.25.0 is BSD-3-Clause; its broad default feature tree and Wasmtime build/runtime size require audit and measurement.
- ClamAV executable/database selection is development-only via environment; release builds have no packaged engine configuration.
- The app exposes local Tauri commands only, with `core:default` capability. There is no authenticated service IPC, service authorization, or durable database writer.
- Scanner and Tauri command results are in-memory; no privileged operations, quarantine, restore, deletion, or updates are implemented.
- No Defender, Firewall, UAC, Secure Boot, or HVCI setting was changed.

## Residual risks

FreshClam signature refresh, rule signature/provenance, service ACL/caller authorization, worker isolation, file identity/TOCTOU, reparse handling, and quarantine safety remain unimplemented or unreviewed. `cargo-audit` and `cargo-deny` were unavailable. The installed definitions are stale, so a no-detection scan is not a clean security verdict.
