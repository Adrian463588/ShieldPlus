# Security review

## Scope reviewed

Reviewed the new SQLite boundary, migration, report serialization, job ID generation, existing Quick Scan command wiring, contract additions, and changed UI status copy.

## Findings

- **PASS, narrow scope:** SQL values are bound parameters; dynamic SQL is limited to a private test helper with a fixed internal table name. Foreign keys and transactional writes are enabled.
- **PASS, narrow scope:** schema creation rechecks `user_version` inside an immediate transaction; an eight-way concurrent first-open test reproduces and then prevents duplicate table creation.
- **PASS, narrow scope:** scan job IDs use UUID v4, and persisted report size is bounded before serialization is stored and during latest-report loading.
- **PASS, narrow scope:** UI does not receive successful completion before persistence succeeds; current protection state is still unavailable.
- **OPEN architectural risk:** the unprivileged Tauri process owns the SQLite writer in this slice, contrary to the intended service-only writer. Do not use this design for privileged or shared-user security state.
- **OPEN recovery risk:** app-data/database initialization errors are no longer propagated from Tauri setup, and state construction returns a typed history error. A dedicated dashboard-level storage-health indicator and recovery controls are not implemented; native startup in this condition was not tested.
- **OPEN privacy risk:** report paths are stored locally in plaintext as part of the existing report payload. ACL hardening, retention, and user-facing deletion controls are not implemented here.
- **OPEN integrity risk:** SQLite file ACL/recovery and corruption handling have no service-level protection or dedicated recovery process.

No independent security audit, Windows service IPC test, dependency audit, installer ACL review, fuzzing, or exploit testing was performed. `cargo audit` and `cargo deny` are unavailable in the current toolchain. This report is a scoped code review, not security assurance or release approval.
