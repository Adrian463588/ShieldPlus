# Scan history list implementation plan

## Goal

Expose persisted Quick Scan history and report details through bounded, typed Tauri calls in the existing Activity History screen. Fix startup so a history read failure does not impersonate a runtime bridge failure.

## Scope

- Add typed page/entry contracts and bounded SQLite history queries.
- Add Tauri commands for listing one page and retrieving a report by persisted job ID.
- Integrate loading, empty, content, error, retry, and browser-preview states using current UI tokens.
- Keep service-owned persistence, generic event history, export, quarantine, and production scan claims out of this slice.
- Add tests before implementation; retain Sprint 1 acceptance gate until the remaining service/native-engine requirements have evidence.

## Steps

1. Add failing Rust tests for bounded newest-first pagination and report lookup.
2. Implement typed contracts, SQLite queries, and commands with parameterized SQL and bounded inputs.
3. Add failing IPC client tests, then typed frontend calls.
4. Implement the Activity History list and selected report states; decouple runtime health from history hydration.
5. Render/review the focused design delta, run Rust and desktop checks, and record limitations in Revision 09.
6. Commit, push, open a PR, wait for required checks, and merge only if repository policy gates pass.
