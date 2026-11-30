# Changelog

## Revision 08

- Added versioned SQLite persistence for terminal Quick Scan reports, findings, and issues.
- Added UUID scan job identifiers to avoid collisions across process restarts.
- Changed `get_last_scan` to load the saved report and made Quick Scan report persistence part of successful completion.
- Added engine attribution to scan findings and the existing result UI.
- Documented the temporary desktop-owned SQLite boundary and Sprint 1–2 blockers.
- No Sprint 3–7 product features were implemented.
