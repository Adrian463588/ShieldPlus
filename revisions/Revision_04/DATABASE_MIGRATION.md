# Database migration

Status: **NOT RUN**. No SQLite dependency, schema migration, or durable scan record exists. `get_last_scan` reads the latest report from in-process memory; it is lost on restart.

The canonical data model remains `docs/DATA_SCHEMA.md`. Before persistence work, reconcile the service as the sole writer with the desktop-only scan slice. The eventual first migration should cover the approved scan job/result records with foreign keys, parameterized queries, an atomic versioned migration, indexes, retention and migration/reopen tests. Do not claim history, event logging, quarantine journaling, or restart recovery until those behaviors have test evidence.
