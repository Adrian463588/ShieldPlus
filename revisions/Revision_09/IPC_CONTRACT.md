# Revision 09 IPC delta

The commands below are in-process Tauri v2 commands. They do not implement the authenticated Windows named-pipe service contract.

| Command | Request | Response | Bounds / errors |
|---|---|---|---|
| `get_scan_history` | `{ page: u32 }` | `{ entries, page, hasMore }` | 25 metadata entries/page; page <= 10,000; `InvalidState` for out-of-range. |
| `get_scan_report` | `{ jobId: string }` | `ScanReport \| null` | ID <= 64 bytes; parameterized lookup; missing record is `null`. |

`ScanHistoryEntry` fields: `jobId`, `mode`, `status`, `endedAtUnixSeconds`, `scannedFiles`, `skippedFiles`, `detectedFiles`, `errorFiles`. Entries contain no verdict, so the UI cannot infer that no detections means clean.
