# IPC contract delta

This revision updates the existing typed Tauri contract; it does not create a new service transport.

| Command | Request | Response | Behavior |
|---|---|---|---|
| `get_last_scan` | none | `ScanReport \| null` | Reads the most recent report from local SQLite using a blocking worker. |
| `start_quick_scan` | existing request and progress `Channel` | `ScanReport` | Persists terminal report first; returns an internal error if local persistence fails. |

Finding payloads now identify `clamAv` or `yaraX`. Current findings are attributed to ClamAV only. No caller-supplied identity, verdict, file permissions, or privileged path was introduced.

The desktop process is not an authenticated service client. Named-pipe authentication, caller identity validation, operation authorization, message bounds, reconnect/resynchronization, and service health commands remain open. The service IPC gate is therefore still BLOCKED.
