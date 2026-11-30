# Sprint 1–2 regression audit

Baseline: `3821d12`, Windows 11 Pro x64 build 26300. The repository's latest prior acceptance is [Revision 05](../Revision_05/ACCEPTANCE.md), which says Sprint 2 is **NOT ACCEPTED**. Revision 06 explicitly carries that status forward.

| Area | Status | Actual evidence / gap |
|---|---|---|
| Cargo workspace, formatting, Clippy | VERIFIED (checks only) | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `cargo test --workspace --locked` exited 0. This is not feature acceptance. |
| Tauri / Rust build | VERIFIED (compile only) | `npm --prefix apps/desktop run tauri:build` exited 0 and emitted `shieldplus-desktop.exe` with `--no-bundle`. Installer and runtime behavior are not verified. |
| Quick Scan engine adapter | VERIFIED (narrow fixture) | ClamAV 1.5.3 benign runtime test passed with explicit local executable/database configuration. No malicious fixture used. Signature freshness/effectiveness and full coverage were not established. |
| YARA-X | VERIFIED (isolated test only) | Deterministic benign YARA rule test passed; YARA-X is not connected to the production file-scan path and there is no verified production rule generation. |
| Tauri frontend contract | VERIFIED (unit only) | Frontend typecheck/lint and 6 Vitest tests passed. Tests mock Tauri `invoke`; native UI-to-backend flow was not run. |
| Scan progress/cancel | BLOCKED for acceptance | Basic in-memory Quick Scan channel and cancel behavior exist with unit tests. No persisted, service-owned jobs, history, recovery, or native end-to-end evidence. |
| Full/Custom Scan | BLOCKED | Not implemented in current backend slice. |
| FreshClam update/activation | BLOCKED | No update job, verification, staged activation, rollback, or offline generation management is implemented. No update was attempted. |
| SQLite scan history | BLOCKED | No production SQLite store/migrations or service-only writer is implemented. Latest report/active scan are process memory. |
| Quarantine / restore / delete / exclusions | BLOCKED | Not implemented; no destructive file operation was run. |
| Windows Security Service / authenticated IPC | BLOCKED | Runtime status reports service `NotImplemented`; no independent service or authenticated named-pipe flow exists. |
| Continuous file monitoring | BLOCKED | No service event source or event-to-scan pipeline is implemented. |
| USB detection / auto-scan | BLOCKED | No device-notification adapter or physical-device test was performed. |
| Scheduler / resource profiles | BLOCKED | No persistent scheduler or background execution was found. |
| Installer / uninstaller | BLOCKED | Tauri `--no-bundle` compile only; no installer lifecycle validation. |

No blocking defect in the tested development slice was identified by these checks. This was not a security code audit or independent review. Sprint 1–2 remain unaccepted because the missing capabilities above are P0 requirements, not because the build failed.
