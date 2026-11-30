# Sprint 1–2 Requirement Traceability

The canonical requirements and acceptance criteria remain in docs/PRD.md and docs/REQUIREMENTS_TRACEABILITY.md. This revision records current evidence/status only.

| ID | Sprint | Priority | Status | Evidence / blocker |
|---|---:|---:|---|---|
| E00-F01 | S1 | P0 | BLOCKED | No installer, onboarding, install/upgrade/uninstall VM test. |
| E00-F02 | S1 | P0 | BLOCKED | Local Tauri health reads engine state, but no service health or disconnect/resync proof. |
| E00-F03 | S1 | P0 | NOT RUN | No tray/service background operation or native accessibility run. |
| E01-F01 | S1 | P0 | BLOCKED | Dev-only Quick Scan; stale signatures; configured runtime test ignored. |
| E01-F02 | S1 | P0 | NOT RUN | Full Scan absent. |
| E01-F03 | S1 | P0 | NOT RUN | Custom picker/path flow absent. |
| E01-F04 | S1 | P0 | NOT RUN | Scan cache absent. |
| E01-F05 | S1 | P0 | BLOCKED | Fail-closed contract tests pass; production YARA integration/rules absent. |
| E01-F06 | S1 | P0 | BLOCKED | Tauri progress exists; persisted terminal job/recovery/native cancellation acceptance absent. |
| E02-F01 | S1 | P0 | NOT RUN | Quarantine absent. |
| E02-F02 | S1 | P0 | NOT RUN | Restore/delete absent. |
| E02-F03 | S1 | P0 | NOT RUN | Exclusions absent. |
| E03-F01 | S1 | P0 | BLOCKED | FreshClam activation absent; host database unavailable/stale per Revision_04. |
| E03-F02 | S1 | P0 | BLOCKED | No signed/provenanced YARA bundle or updater. |
| E03-F03 | S1 | P0 | NOT RUN | No signed application/engine update and rollback. |
| E03-F04 | S1 | P0 | NOT RUN | No verified offline import. |
| E09-F01 | S1 | P1 | NOT RUN | No persistent activity/event feed or native notifications. |
| E09-F02 | S1 | P1 | NOT RUN | No persisted authorized service policy. |
| E09-F03 | S1 | P0 | BLOCKED | No installer lifecycle or advisory/license audit. |
| E09-F04 | S1 | P0 | BLOCKED | No independent detection efficacy or release assurance evidence. |
| E04-F01 | S2 | P0 | BLOCKED | No service, production scanner pipeline, durable writer, monitor, or reconciliation. |
| E04-F02 | S2 | P0 | BLOCKED | No service, device API, stable volume identity, scan/removal lifecycle. |
| E04-F03 | S2 | P0 | BLOCKED | No service scheduler or durable schedule/job store. |
| E04-F04 | S2 | P0 | BLOCKED | No resource profiles, bounded background queue, or evidence that throttling preserves baseline protection. |

## Evidence crosswalk

- Rust and frontend checks: TEST_RESULTS.md and evidence/raw-logs/.
- Service, monitoring, USB, scheduler, persistence, and response source state: SPRINT_1_REGRESSION_AUDIT.md and feature reports.
- Performance: PERFORMANCE_REPORT.md.
- Security scope and limits: SECURITY_REVIEW.md.
