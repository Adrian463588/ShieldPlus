# Data schema (logical, proposed)
SQLite local, service sole writer, WAL only after compatibility evaluation, foreign keys on, transactional migrations and backup before migration. UTC timestamps; display local timezone. UUID identifiers. Tables:
- scan_job(id, mode, scope_json, status, created_at, started_at, ended_at, generation, scanned, skipped, detected, errors, cancel_requested)
- scan_result(id, job_id FK, file_identity, path, sha256, verdict, reason, coverage_json, timestamp)
- detection(id, result_id FK, engine, rule_id, severity, confidence, action_state)
- quarantine(id, detection_id FK, original_path, vault_id UNIQUE, sha256, size, state, created_at, restored_at)
- engine_generation(id, engine, version, signature_version, source, verified_at, active, manifest_hash)
- event(id, timestamp, category, severity, correlation_id, redacted_details_json)
- firewall_rule(id, owner_id, application_identity, direction, action, profile, state, platform_rule_id)
- schedule(id, kind, scope_json, timezone, next_run, enabled)
- settings(key PRIMARY KEY, value_json, revision, updated_at)
- update_job(id, provider, version, state, error_code, reboot_required)
Indexes on job/date, event/date/severity, quarantine/state, rule/platform ID. Retention proposed 30 days detailed scan/activity logs, user configurable; preserve quarantine until explicit removal. Never store full file contents in DB; vault separate. Encrypt sensitive secrets with OS facilities; protect DB with ACL. Journal quarantine transitions pending -> isolated -> restored/deleted or failed; verify file hash before state commit. Recovery reconciles journal and vault. Export redacted by default. No database access from frontend.

## Revision 08 interim implementation

Schema `user_version=1` transactionally creates `scan_job`, `scan_result`, and `detection`. It stores a versioned JSON snapshot of each terminal-report contract (8 MiB maximum) alongside actual scan counters, finding metadata, and issues. Findings and issues are persisted; the current ClamAV adapter does not emit per-file clean rows, file identity, or SHA-256, so those values are not fabricated. Foreign keys are enabled and writes for one terminal report use a single transaction.

This slice is opened by the unprivileged Tauri backend under the application data directory. It is a single-process development writer and does **not** satisfy the intended Windows-Service-only writer, service ACL, retention, backup/recovery, or cross-process coordination requirements. It is not accepted as the final data architecture.


## Revision 02 alignment
Canonical product feature IDs and business rules: [PRD](PRD.md); architecture and proposed ERD extensions: [ARCHITECTURE](ARCHITECTURE.md); [traceability](REQUIREMENTS_TRACEABILITY.md). Use [agent tool registry](AGENT_TOOLCHAIN.md), [revision workflow](REVISION_WORKFLOW.md) and [wireframe workflow](WIREFRAME_WORKFLOW.md) for current governance. Historical baseline remains intact; proposed schema/IPC additions require approved migration/change delta before implementation.

## Schema v3 Additions (`Revision 14`)

SQLite `user_version = 3` preserves `v1`/`v2` tables transactionally (`IMMEDIATE` transaction) and adds:
- `integrity_baseline(id, path UNIQUE, sha256, size_bytes, signature_status, publisher, status, approved_at, last_checked_at)` — stores user-approved SHA-256 + Authenticode baseline snapshots (`E12-F02`).
- `canary_state(id, enabled, directory, canary_files_json, status, last_event_unix, last_event_detail)` — stores alert-only synthetic canary decoy configuration and trigger state (`E12-F03`).
- `correlated_threat(id, dedup_key UNIQUE, subject_path, sha256, engines_json, severity, hit_count, first_seen_unix, last_seen_unix, summary)` — deduplicates detections across ClamAV, YARA-X, Integrity Baselines, and Canary decoys (`E12-F05`).
