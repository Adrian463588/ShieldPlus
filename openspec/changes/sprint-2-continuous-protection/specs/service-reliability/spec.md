# Windows Service Reliability

Requirement IDs: E00-F03 and supporting dependency for E04-F01 through E04-F04.

The Windows Service Control Manager starts a restricted Rust service independently of the Tauri UI. It reports health and coverage, handles stop/shutdown/resume, supervises bounded worker recovery, and persists active job state. Local IPC uses a restrictive DACL, rejects remote clients, derives identity from OS tokens, authorizes each operation, rejects oversized messages, and fails closed when identity/impersonation checks fail. Reopening the UI retrieves an authoritative snapshot before event subscription.

Acceptance requires a disposable Windows VM: install, automatic startup, stop, failure/recovery bounds, unauthorized and remote IPC denial, frontend close/reopen, sleep/resume, reboot, uninstall, and no orphaned service.
