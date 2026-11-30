# Revision 04 IPC contract

## Current local Tauri command contract

These commands are app-local and unprivileged. They are not the target authenticated Windows Service named-pipe protocol.

| Command | Request | Response | Runtime behavior |
|---|---|---|---|
| `get_runtime_status` | none | `RuntimeStatus` | Probes the configured ClamAV executable; reports YARA-X unavailable and service not implemented. |
| `get_last_scan` | none | `ScanReport \| null` | Returns only the latest report held in this desktop process. |
| `start_quick_scan` | `{ onProgress: Channel<ScanProgress> }` | `ScanReport` | Selects configured Quick Scan roots, streams measured start/progress/terminal counters, and returns the terminal report. Only one scan may run at a time. |
| `cancel_scan` | `{ jobId: string }` | `void` | Requests cooperative cancellation for the active matching job. Current-code end-to-end cancellation has not been rerun after latest changes. |

The frontend contract mirrors these Rust DTOs in `apps/desktop/src/api.ts`; errors are typed `ApiError` values. Progress channel messages are throttled to 200 ms unless the detection count changes. There is no persistent job ID lookup after restart.

## Security limits

The default Tauri capability grants only `core:default`; there are no shell, filesystem, dialog, network, or service permissions. UI commands do not expose privileged operations or arbitrary paths. No authenticated desktop-to-Windows-Service IPC exists. Never treat local Tauri command registration as proof of service authentication or authorization.
