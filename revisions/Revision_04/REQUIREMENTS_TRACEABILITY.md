# Revision 04 requirement traceability

Statuses use only VERIFIED, FAILED, BLOCKED, and NOT RUN. Canonical IDs and acceptance criteria remain in `docs/PRD.md` and `docs/REQUIREMENTS_TRACEABILITY.md`. This revision lists every Sprint 1 feature, release gate, and NFR; later-sprint capabilities are explicitly deferred.

| Feature ID | Evidence in this revision | Status | Open acceptance evidence |
|---|---|---|---|
| E00-F01 Install & onboarding | No installer or onboarding flow. Release executable alone was built. | BLOCKED | Signed installer, fresh-VM install/upgrade/uninstall, setup cancellation and offline/degraded states. |
| E00-F02 Health dashboard | Native UI reflected actual ClamAV stale state, unavailable YARA-X, missing service, and Unknown protection. `evidence/test-results/native-ui-run.md` | BLOCKED | Service-disconnect/error-state acceptance and saved live screenshot remain open. |
| E00-F03 Tray & accessibility | No tray/service persistence or DPI/screen-reader acceptance run. | NOT RUN | Close/reopen UI with service alive, keyboard/screen-reader and 100–200% DPI native tests. |
| E01-F01 Quick Scan | Debug Tauri flow scanned 8 sandbox files; 0 detections, 0 skipped, 0 errors. Stale signatures and missing YARA caused Unknown/Partial. | BLOCKED | Packaged release engine configuration, current verified signatures, complete coverage, and broader traversal/error fixtures. |
| E01-F02 Full Scan | No implementation or test. | NOT RUN | Fixed-volume discovery, bounded traversal, access-denied/reparse handling, cancel and resource tests. |
| E01-F03 Custom/context scan | No picker, selection command, or implementation. | NOT RUN | Native picker, path validation, access checks and injection/edge-case tests. |
| E01-F04 Smart scan/cache | No cache implementation. | NOT RUN | Content/file identity and engine-generation invalidation tests. |
| E01-F05 Multi-engine verdict | Contract tests reject Clean without both fresh engines and complete coverage; YARA-X benign rule test passes. | BLOCKED | Reviewed production rule source/provenance, runtime wiring and actual two-engine detection tests. |
| E01-F06 Scan control/report | Native progress channel and terminal report displayed actual counts; latest report is in process memory. Cancellation was not rerun after the latest changes. | BLOCKED | Current-code cancel, persisted terminal state, restart recovery and native negative/error scenarios. |
| E02-F01 Quarantine | No implementation or test. | NOT RUN | Restricted vault, file identity/hash validation, journaling, crash recovery and service authorization. |
| E02-F02 Restore/delete | No implementation or test. | NOT RUN | Collision handling, integrity verification, confirmation and unauthorized-request tests. |
| E02-F03 Exclusions | No implementation or test. | NOT RUN | Scoped policy, revision conflict and skipped-item reporting tests. |
| E03-F01 Signature updates | No FreshClam integration; local database is stale and no update was run. | BLOCKED | Verified staged activation/rollback, schedule, offline behavior and update interruption tests. |
| E03-F02 Rule/feed updates | No verified rule bundle or updater. | BLOCKED | Rule source/license/provenance, signature/downgrade/corruption rejection and atomic activation tests. |
| E03-F03 Application/engine updates | No application updater, signed package, or tested rollback. | BLOCKED | Signed staged update, health validation, interruption and rollback tests. |
| E03-F04 Offline import | No import flow. | NOT RUN | Compatibility/authenticity validation and offline activation tests. |
| E09-F01 Activity & notifications | Activity/history is not persisted; no notification backend or event feed is connected. | NOT RUN | Persisted events, redaction, retention, pagination and native notification delivery tests. |
| E09-F02 Settings & policy | No persisted settings or authorized policy commands. | NOT RUN | Validation, revision conflict, service authorization and restart-persistence tests. |
| E09-F03 Supply chain & release | Tauri executable compiled; no installer or uninstall test. Dependency/license audit tools unavailable. | BLOCKED | SBOM, license/dependency audit, signed package and clean-VM install/upgrade/uninstall. |
| E09-F04 Independent assurance | Limited independent scanner code review completed; no lab/detection-efficacy assessment. | BLOCKED | Approved independent evidence before any standalone protection claim. |

## Nonfunctional requirements

| Requirement ID | Evidence | Status | Remaining verification |
|---|---|---|---|
| NFR-01 Resource budgets | One idle 5-second release process-tree sample: 375.41 MiB aggregate working set, 1.88% CPU; executable 19,884,032 bytes. | BLOCKED | Required 10-minute idle, UI/service split, active scan, disk I/O and peak measurements. |
| NFR-02 IPC latency/queues | ClamAV output uses a bounded queue and Tauri progress updates are throttled to 200 ms; no latency benchmark. | NOT RUN | p95 command latency, queue/backpressure and disconnect stress tests. |
| NFR-03 Confidentiality/least privilege/authentication | Core-only Tauri capability; no shell/fs/dialog/network plugin. No service authentication exists. | BLOCKED | Authenticated service IPC, authorization negatives, path/sample confidentiality audit. |
| NFR-04 Crash recovery/atomic update/quarantine | These subsystems are not implemented. | NOT RUN | Fault injection, interrupted update, vault/database crash recovery, reboot tests. |
| NFR-05 Native accessibility/responsiveness | Existing compact design retained; no native DPI, screen-reader, contrast or keyboard evidence saved. | NOT RUN | Native resolution/DPI, keyboard/screen reader and visual review with saved screenshots. |
| NFR-06 Open-source/dependency obligations | YARA-X license noted; `cargo-audit`/`cargo-deny` unavailable. | BLOCKED | Full dependency inventory, SBOM and license/advisory review. |
| NFR-07 Defender/Windows compatibility | No Defender, UAC, Secure Boot, HVCI or Firewall settings were changed. No clean-VM compatibility matrix. | BLOCKED | Supported Windows VM matrix, Defender coexistence and install/uninstall verification. |
| NFR-08 Maintainability/architecture | Cargo workspace, Clippy with warnings denied, tests and typed contracts passed. Service boundaries, ADR coverage and full review remain incomplete. | BLOCKED | Review complete system boundaries, ADRs, service ownership and release acceptance. |

## Product business rules

| Rule ID | Evidence | Status | Remaining verification |
|---|---|---|---|
| BR-01 Clean requires all required engines; skipped/error coverage is not clean | Contract tests reject Clean for stale/missing engine or skipped/error files; no production YARA engine is active. | BLOCKED | Current signatures, active reviewed rule generation, encrypted/archive edge cases and full coverage tests. |
| BR-02 UI health derives from service capability state | Dashboard displays Rust runtime DTO; no service exists, so status remains Unknown/NotImplemented. | BLOCKED | Disconnect/reconnect and service health synchronization tests. |
| BR-03 Sensitive/destructive operations require authenticated authorization | No sensitive/destructive operation or service authorization is implemented. | NOT RUN | Authenticated caller and denial-path tests before such operations ship. |
| BR-04 No action on stale preview or conflicting revision | No preview, quarantine, policy, or destructive action exists. | NOT RUN | Stale preview and revision conflict tests after operations are implemented. |
| BR-05 Offline mode preserves last verified generation and shows age | Definition age is displayed; update generation management is absent and installed definitions are stale. | BLOCKED | Offline update/rollback tests and last-known-good generation evidence. |
| BR-06 Do not disable Defender/UAC/Secure Boot/HVCI | No such Windows setting was modified during this revision. | VERIFIED | Keep unchanged through future installer/service tests. |
| BR-07 No data upload by default | No remote backend/update client; Tauri has no network plugin capability. No samples or user paths were uploaded. | VERIFIED | Review any future update/network implementation before adding it. |
| BR-08 No unverified third-party driver | No driver is included or installed. | VERIFIED | Driver signing, HVCI and approval gates remain mandatory if a future driver is proposed. |
| BR-09 Heuristics must be confidence-labelled | No heuristic/behavioral engine is implemented. | NOT RUN | Add confidence semantics and false-positive validation before enabling behavior signals. |
| BR-10 Production release requires security and license review | Full dependency/license audits unavailable; no installer or release approval. | BLOCKED | SBOM, dependency/license review, signed release and independent acceptance. |

## Deferred product features

All feature IDs E04-F01–F04 (Sprint 2), E05-F01–F04 (Sprint 3), E06-F01–F04 (Sprint 4), E07-F01–F05 (Sprint 5), and E08-F01–F05 (Sprint 6) are **NOT RUN**. They are deferred by the canonical roadmap; no firewall, monitoring, ransomware enforcement, native on-access driver, privacy, vulnerability, or maintenance capability is claimed here.
