# Design — Sprint 1 local scan integration

## Boundaries

- React calls typed Tauri commands; it receives no database or filesystem capability.
- Rust owns scan requests, engine readiness, verdict aggregation, persistence, cancellation, and the progress channel.
- `clamscan.exe` is launched by absolute path with argument vectors, never through a shell or the existing `.cmd` wrapper. It receives only app-selected scan targets and explicit read-only flags.
- YARA-X consumes a reviewed active rule generation. An absent or invalid generation is `Unavailable`; the test-only benign rule is never included in production resources.
- A local SQLite migration stores scan jobs and results. Until the Windows Security Service and authenticated pipe exist, this slice runs in the unprivileged desktop backend and cannot continue after the UI process exits.

## Verdict rules

- Any engine detection yields `Detected`, while preserving incomplete coverage details.
- `Clean` requires fresh ClamAV signatures, a valid active YARA-X rule generation, both engines completing, and zero skipped or failed files.
- Missing/stale engine, engine timeout, inaccessible file, parser error, or skipped content yields `Unknown`/`Partial`; no implicit clean.
- Cancelled work stays `Cancelled` and is persisted as a terminal state.

## Security limits

No service privilege, arbitrary shell, engine update, quarantine, restore, deletion, or real-time protection is added. File access is limited to the current user. These limits must remain visible in status and documentation.

## Revision 04 implementation status

The contract, ClamAV adapter, test-only YARA-X module, in-process Tauri commands/channel, Quick Scan UI flow, and native benign run are implemented. Revision 08 adds a versioned SQLite store for terminal Quick Scan reports, findings, and issues; `get_last_scan` now survives reopening the desktop database. This remains an interim unprivileged desktop writer and does not satisfy the intended service-only writer. The Tauri commands do not implement the Windows Security Service named pipe or service authentication. Release builds currently have no packaged ClamAV configuration. YARA-X is not wired into runtime scans because there is no reviewed active production rule generation. These gaps keep the change open and the Sprint 1 acceptance gate blocked.

## Revision 09 history-list delta

The Activity History screen now consumes `get_scan_history(page)` and `get_scan_report(job_id)` over in-process Tauri IPC. Pages are metadata-only, fixed at 25 entries, bounded to page index 10,000, and ordered by `ended_at DESC, rowid DESC`. Full report JSON is loaded only when the user opens a saved entry. Runtime health and latest-history hydration are independent; storage failure does not impersonate a bridge disconnect. This is still Quick Scan-only history in the unprivileged desktop database; generic activity events, export/redaction, service ownership, and authenticated service IPC remain open.
