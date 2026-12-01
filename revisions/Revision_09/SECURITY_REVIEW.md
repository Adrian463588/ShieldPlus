# Security review

## Reviewed controls

- History listing returns a fixed maximum of 25 metadata rows and rejects page indexes above 10,000.
- SQLite values are bound parameters; the report ID is limited to 64 bytes.
- Full report JSON is fetched only by selected ID and remains subject to the existing 8 MiB cap.
- Frontend gains no database, filesystem, shell, or elevated capability.
- No new dependencies, privilege, security setting, or network behavior was introduced.
- Zero detection count is not displayed as a clean verdict.

## Limits

This was a focused code review, not an independent security audit. Tauri commands are in-process and do not authenticate a Windows Service. The desktop remains the SQLite writer. Report details contain paths already stored by the application. Logs and exports are not added. `cargo-audit`, `cargo-deny`, service authorization, installer ACLs, and native negative/security tests were not run in this revision.

## Result

No new security blocker was found in the added history path. Sprint 1/2 and release security gates remain open.
