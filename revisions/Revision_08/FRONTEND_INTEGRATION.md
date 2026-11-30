# Frontend integration

The existing `get_last_scan` typed Tauri command now reads the latest persisted report. `start_quick_scan` only returns the terminal report after its SQLite transaction commits. Findings include an engine label; the current runtime can report ClamAV, while YARA-X remains unavailable. The dashboard continues to report protection as unavailable rather than implying service protection.

The approved Scan Results wireframe and token set were reused. This change adjusts result/engine copy only; no new layout or screenshot is claimed. Frontend tests mock Tauri calls and establish component behavior only, not native IPC or Windows service functionality.

| State | Behavior |
|---|---|
| Loading / no prior scan | Existing empty/loading state remains. |
| Saved report | Latest persisted result and actual finding engine are displayed. |
| IPC / storage error | Existing error path is retained; a failed save is not rendered as a persisted successful report. |
| Protection health | Remains unavailable until the service and scanner health are connected. |
