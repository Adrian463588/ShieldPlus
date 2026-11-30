# Durable scan history implementation plan

> **For Codex:** follow this plan in the isolated worktree with red-green verification for each behavior. Keep the Sprint 1 acceptance gate open until service ownership and native end-to-end requirements are independently satisfied.

**Goal:** Persist real completed scan reports and finding records in local SQLite so `get_last_scan` survives desktop restart.

**Architecture:** Add one focused Rust persistence module to the Tauri backend. It owns a single SQLite connection behind a mutex, applies an atomic `user_version` migration, uses bound parameters, and stores the serialized report plus normalized job/finding rows. The Tauri process is the only writer in this interim development slice; moving the writer into the Windows service remains a separate required Sprint 1 task.

**Tech stack:** Rust 2024, Tauri 2.13, rusqlite 0.43 with bundled SQLite, serde/serde_json, tempfile for isolated tests.

## File map

- `apps/desktop/src-tauri/src/scan_history.rs` — migration, transaction, report retrieval, and isolated SQLite tests.
- `apps/desktop/src-tauri/src/main.rs` — initialize the store in Tauri setup using the app-data directory; fail startup with a clear error if required storage cannot open.
- `apps/desktop/src-tauri/src/backend.rs` — persist terminal reports and make `get_last_scan` read durable state off the async executor.
- `apps/desktop/src-tauri/Cargo.toml`, `Cargo.lock` — pin and lock reviewed direct dependencies.
- `crates/shieldplus-contracts/src/scan.rs` — deserialize the persisted report and identify the engine for each finding.
- `apps/desktop/src/api.ts`, `apps/desktop/src/App.tsx` — carry engine attribution into findings and replace session-only copy with accurate local-storage states.
- `apps/desktop/design/specs/persisted-scan-result.md` — record the existing wireframe/token reuse and state behavior.
- `openspec/changes/sprint-1-scan-integration/tasks.md` — mark only the implemented SQLite slice, retaining service ownership and end-to-end work as open.
- `revisions/Revision_08/` — evidence, limitations, traceability, and handoff for this partial recovery slice.

## Task 1 — Store migration and round-trip

1. Add a failing in-memory/file-backed store test for opening the store, saving one report, and reading that report back exactly.
2. Run the targeted test and verify the failure is caused by the missing store API.
3. Add the pinned rusqlite dependency and implement schema version 1 with `scan_job`, `scan_result`, and `detection` tables plus foreign keys and a job index.
4. Insert a report and its actual findings in one transaction; use prepared, parameterized statements.
5. Re-run the targeted test and confirm report round-trip and migration succeed.
6. Add tests that reopen the database, preserve two jobs in newest-first order, and roll back all rows when any insert fails.

## Task 2 — Backend integration

1. Add a failing backend test proving the latest report is retrieved from a reopened store rather than process memory.
2. Initialize the store from Tauri's app-data directory during setup; create only that directory and keep database access in Rust.
3. Persist the completed report before returning success to the frontend. If persistence fails, return a typed internal error and do not report a successful end-to-end scan.
4. Make `get_last_scan` load the persisted report on a blocking worker.
5. Run the backend/store tests and type/lint checks; inspect that no frontend filesystem/database capability was added.

## Task 3 — Review and handoff

1. Update the existing Sprint 1 OpenSpec task and create Revision 08 with actual command results and limitations.
2. Review transaction boundaries, SQL parameterization, thread safety, JSON schema compatibility, data path, and failures.
3. Run formatting, Clippy, workspace tests, desktop type/lint/build checks, and the existing benign ClamAV test only where available; retain exit codes.
4. Verify on Windows that report retrieval survives an app process restart only if the native app can be launched and exercised in this session; otherwise mark it NOT RUN.
5. Commit the focused feature branch, push, open PR, wait for required checks, and merge only through repository policy.

## Acceptance

- A completed report survives store close/reopen and preserves exact report fields.
- Each persisted detection links to its scan result and job through enabled foreign keys.
- Migration is atomic and idempotent for supported schema versions.
- Database operations use a single serialized writer, parameterized SQL, and bounded result loading.
- UI still receives backend-confirmed values; no fake data, privileged filesystem access, or new frontend storage permission is added.
- This slice does not claim service-owned persistence, background survival, scan history UI, full Sprint 1 acceptance, or a production release.

## Review focus

- Serialize/deserialize compatibility of the existing IPC report contract.
- Failure after a completed scan but before persistence; must not return an unpersisted success.
- Reopening and migration failure behavior.
- Whether the app-data directory and SQLite file are created without broadening Tauri capabilities.
- Ensure user-provided scan paths or findings never become SQL syntax.
