# Database migration

Schema version 1 is applied atomically using SQLite `user_version`. It creates:

- `scan_job`: job ID, mode/scope, terminal status, timestamps, engine generation placeholder, counters, report format version, and typed report JSON.
- `scan_result`: detection or issue row linked to the job, with nullable identity/path/hash fields and serialized engine coverage.
- `detection`: result-linked engine, rule ID, nullable severity/confidence, and action state.

Foreign keys are enabled on every opened connection; child tables cascade with job deletion. Indexes support recent-job and per-job-result queries. One transaction writes each report and all child rows. Report payloads are capped at 8 MiB before writing and when reading.

This migration is an interim desktop-process store, not the final service-owned database architecture. It does not yet implement retention, database backup/recovery, service ACLs, or independent schema migration fixtures. No claims are made about hashes or stable file identities: the current scanner contract does not produce them.
