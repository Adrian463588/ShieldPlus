# Sprint 13 — Functional Repair, Reliability, Native Windows Validation & Release

- Identifier: `sprint-13-functional-reliability-release`
- Status: Active OpenSpec delta extending `main` @ `402a0bf` (`v0.1.0-alpha.2`).

## Problem Statement

1. **BUG-001 / BUG-002 (Scan stuck in `Queued`, fake `35%` bar, zero counters)**: `run_scan_pipeline` walks all target directories and sequentially hashes every file up to 64 MiB before emitting `Running` progress, while `ScanView.tsx` hardcodes `35%` when `totalFiles` is unset. `App.tsx` does not reconcile active service jobs across navigation or reopen.
2. **BUG-003 (Single scan slot blocks concurrent jobs)**: `ServiceContext::active_scan` (`Option<ActiveScanHandle>`) and `App.tsx` (`scanPending: boolean`) reject launching Quick Scan and Full Scan concurrently.
3. **BUG-004 (Incomplete scan summary & targets)**: `ScanReport` omits quarantine counts (`auto_quarantine_findings` runs after saving report), Full Scan lacks drive selection, Custom Scan lacks native file/folder pickers, and `ScanView` lacks scan history browsing.
4. **BUG-005 / BUG-006 (Incomplete Update Center)**: Only `threatFeed` and `yaraRules` generations appear; `ClamAv` database discovery ignores `freshclam.conf` `DatabaseDirectory` and `%PATH%`, no upstream version check confirms whether `ShieldPlus application`, `ClamAV engine`, `Virus definitions`, `YARA rules`, or `Threat intelligence` are `"Up to date"`, `"Update available"`, or `"Offline"`, and no app installer verification/download flow exists.
5. **BUG-007 / BUG-008 (Preview-oriented Cleanup & UI clutter)**: `Utilities > Cleanup` exposes `"Preview cleanup"` and developer paths instead of an `Analyze -> Select categories -> Clean <total> -> Confirm -> Results` workflow, while raw enum identifiers and stretched controls clutter Scan and Updates.
6. **BUG-009 / BUG-010 (Regression & Release)**: Native Windows verification and `v0.1.0-alpha.3` NSIS installer + portable ZIP release artifacts must pass end-to-end and sit cleanly at the top of `README.md` and GitHub Releases.

## Non-Goals & Guardrails

- Keep Microsoft Defender, UAC, Secure Boot, HVCI, and Windows Firewall enabled.
- Never disable TLS certificate verification, ECDSA bundle verification, or SHA-256 verification.
- Never run unverified arbitrary shell commands or remove personal files, browser cookies/passwords, or OS system files.
- Never fabricate `"Up to date"`, percentages, or scan completion when offline, errored, or incomplete.
