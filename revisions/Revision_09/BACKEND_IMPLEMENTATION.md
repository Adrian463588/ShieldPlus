# Backend implementation

`crates/shieldplus-contracts/src/scan.rs` defines serializable metadata entry/page types. The page size is fixed at 25 and page indexes above 10,000 are rejected.

`ScanHistoryStore::list_page` reads only IDs, mode, terminal status, timestamps, and counters, ordered by `ended_at DESC, rowid DESC`. It uses bound SQLite values and reads at most 26 rows to compute `hasMore`. Negative stored numeric values and unknown statuses are returned as errors.

`ScanHistoryStore::by_id` validates a 64-byte maximum ID, selects with a bound parameter, and retains the existing 8 MiB report size limit. Full report JSON is read only for a requested saved ID. No schema change was needed.

Tauri commands run SQLite reads via `spawn_blocking`. `get_scan_history` returns `InvalidState` for an out-of-range page; storage/worker failures return a typed internal error. `get_scan_report` returns `null` for a missing ID.

The database is still opened and written by the unprivileged desktop process. Windows Service ownership, authenticated service IPC, cross-process coordination, and recovery are not implemented by this slice.
