# Requirement traceability — Revision 08

| Requirement | Sprint | This revision's contribution | Status for full requirement | Remaining evidence / dependency |
|---|---:|---|---|---|
| E01-F01 Quick Scan | 1 | Quick Scan terminal report is persisted and latest report survives database reopen. | NOT RUN | Approved scan target coverage, actual ClamAV runtime in this environment, error/skip coverage, service execution. |
| E01-F02 Full scan | 1 | None. | NOT RUN | Full accessible-volume traversal, reparse handling, cancellation, native Windows tests. |
| E01-F03 Custom/context scan | 1 | None. | NOT RUN | Native chooser, path validation/authorization, context action. |
| E01-F04 Smart scan | 1 | None. | NOT RUN | Identity/generation-based cache and invalidation. |
| E01-F05 Multi-engine verdict | 1 | Persisted finding records now include engine attribution. | NOT RUN | Production YARA-X rules/runtime, EICAR and deterministic rule fixtures, coverage verification. |
| E01-F06 Scan control/report | 1 | Terminal report persistence and UUID job IDs. | NOT RUN | Queue, reliable cancel/pause/resume, history/export, actual IPC and native end-to-end. |
| E02-F01..F03 Threat response | 1 | None. | NOT RUN | Quarantine, restore, delete, exclusion policy and authorization. |
| E03-F01..F04 Updates | 1 | None. | NOT RUN | FreshClam, verified rule/app updates, rollback and offline operation. |
| E04-F01..F04 Continuous/device/schedule | 2 | None. | NOT RUN | Service-owned monitoring, USB device lifecycle, scheduler and resource profiles. |
| S3–S7 features | 3–7 | None. | BLOCKED | Sprint 1–2 acceptance gates remain unmet. |

Local database tests are VERIFIED as implementation evidence; they do not change the full feature acceptance status above. Root requirements remain authoritative in `docs/PRD.md` and `docs/REQUIREMENTS_TRACEABILITY.md`.
