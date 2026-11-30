# Sprint 1 Regression Audit

Scope: current workspace source and current local checks, compared with Revision_04 and canonical requirements. This is a source/build regression audit, not proof of complete Sprint 1 behavior.

## Findings

- Existing contract and scanner tests pass. Verdict aggregation is fail-closed in its unit tests: Clean requires both engines and complete coverage.
- The Tauri shell still exposes only runtime status, latest in-memory scan, Quick Scan, and cancellation. It has no service client or durable job store.
- ClamAV is selectable through explicit environment paths only in debug builds. Release builds do not configure a packaged engine.
- YARA-X is pinned and has a deterministic test rule, but no production rule bundle or scan-pipeline integration exists.
- The ignored ClamAV runtime test was not executed because this host lacked explicit engine/database environment paths. Revision_04 recorded stale local signatures; freshness was not re-probed in this revision.
- Quick Scan remains a development slice. Existing acceptance evidence reports stale signatures and Unknown/Partial; this revision did not update signatures.
- Full Scan, Custom Scan, SQLite history, FreshClam activation, quarantine, restore, delete, exclusions, service IPC, tray background operation, and installer lifecycle remain absent.
- Frontend product screens mark unimplemented capabilities as unavailable. Source search found test-only Tauri invoke mocks, not production fabricated detections or scan counters.
- A documentation drift was found and corrected in the active planning crosswalks: the Spec Kit Sprint 0 spec/tasks and OpenSpec Sprint 0 proposal/tasks now include FND-07, matching docs/PRD.md, docs/REQUIREMENTS_TRACEABILITY.md, and the existing FND-07 row in docs/ACCEPTANCE_MATRIX.md. Immutable Revision_03 evidence was not changed.
- The prior independent scanner reviewer confirmed the four recorded scanner fixes. Its residual caveat remains: stderr emitted with ClamAV exit codes 0 or 1 is ignored. This revision did not change that behavior because the expected diagnostic semantics were not established.
- No existing source regression was identified by the checks run. Missing required features remain acceptance blockers rather than regressions.

## Per-feature status

See REQUIREMENTS_TRACEABILITY.md for each Sprint 1 feature and exact status. Summary: Quick Scan and health are BLOCKED; the remainder of Sprint 1 scanning, persistence, response, update, service, and release acceptance is NOT RUN or BLOCKED because its implementation is absent.

## Evidence

Raw command output and exit markers: evidence/raw-logs/. Summary: evidence/test-results/regression-summary.md. Prior native scan and stale-database evidence are historical Revision_04 artifacts and are not represented as fresh Sprint 2 verification.
