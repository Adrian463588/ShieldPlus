# Revision 04 handoff

## Current state

The Rust workspace, typed local Tauri scan slice, existing frontend integration, native benign scan, and core Rust/frontend build checks pass. The live native result was 8 files scanned, 0 detections, 0 skipped, and 0 errors, with stale ClamAV signatures and unavailable production YARA-X rules. Overall result was Unknown/Partial. Do not treat this as Sprint 1 acceptance or production antivirus readiness.

## Required before Sprint 1 acceptance

1. Define and implement the Windows Service, authenticated desktop IPC, worker isolation, lifecycle, authorization, and background continuation.
2. Establish production YARA-X rule provenance/signature policy and verified engine/rule updates with staged activation/rollback; package/configure ClamAV for release.
3. Implement schema migrations and durable scan history under the authoritative service writer.
4. Implement Full/Custom Scan, cancellation and restart recovery tests, then quarantine/restore/delete/exclusions with safe identity, ACL, journaling, and recovery controls.
5. Validate EICAR, update interruption, path/reparse/permission cases, installer/uninstaller, service operation, and native UI flows in an authorized disposable Windows VM.
6. Run cargo dependency/license audits when available, complete resource benchmarks and independent security/accessibility reviews, save live screenshots and raw logs, then obtain acceptance at the Sprint 1 gate.

No EICAR, service registration, update download, quarantine, or destructive operation ran on the development host. No focused commit could be made because this workspace has no Git metadata.
