# Revision 08 test plan

## Scope

Validate only the durable Quick Scan report slice: schema migration, atomic persistence, report size/shape validation, latest-report reads, concurrent first database initialization, frontend contract build, and Tauri compilation.

## Test cases

| ID | Test | Required evidence | Status |
|---|---|---|---|
| R08-T01 | Format, compile, Clippy, and workspace regression | Actual command exit codes | VERIFIED |
| R08-T02 | Report round-trip and file database reopen | Persisted typed report equality | VERIFIED |
| R08-T03 | Failed detection insert rollback | No partial job/result/detection rows | VERIFIED |
| R08-T04 | Oversized report rejection | No partial job row | VERIFIED |
| R08-T05 | Concurrent first migration | Eight openers succeed; one schema created | VERIFIED |
| R08-T06 | Missing storage state | Typed error; no panic | VERIFIED (unit scope) |
| R08-T07 | Frontend types, lint, tests, Vite build | Actual npm output | VERIFIED |
| R08-T08 | Tauri no-bundle release compilation | Built executable and exit code 0 | VERIFIED |
| R08-T09 | ClamAV runtime result persistence from live Quick Scan | Configured local engine and database, native run | NOT RUN |
| R08-T10 | Native storage failure UX, service IPC, installer, security and performance | Windows service/runtime environment | NOT RUN |

The full Sprint 1/2 acceptance plans remain in the canonical test plan. Mocks in existing frontend unit tests do not count as native IPC evidence. No EICAR or live malware fixture was used.
