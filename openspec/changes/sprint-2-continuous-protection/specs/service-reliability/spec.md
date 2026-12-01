# Windows Service Reliability

Requirement IDs: E00-F03 and supporting dependency for E04-F01 through E04-F04.

The Windows Service Control Manager starts a restricted Rust service independently of the Tauri UI. It reports health and coverage, handles stop/shutdown/resume, supervises bounded worker recovery, and persists active job state. Local IPC uses a restrictive DACL, rejects remote clients, derives identity from OS tokens, authorizes each operation, rejects oversized messages, and fails closed when identity/impersonation checks fail. Reopening the UI retrieves an authoritative snapshot before event subscription.

Acceptance requires a disposable Windows VM: install, automatic startup, stop, failure/recovery bounds, unauthorized and remote IPC denial, frontend close/reopen, sleep/resume, reboot, uninstall, and no orphaned service.

## SCM lifecycle slice

Given the native service is registered on a disposable Windows runner under LocalService with a restricted service SID, the service accepts SCM stop and shutdown signals. The test registration sets automatic startup with one SCM restart attempt in a one-hour failure window.

When the desktop requests its existing runtime status, the OS grants only the permissions needed to query service state. It reports process state separately from protection coverage. Health requests confer no control over the service or scan jobs.
