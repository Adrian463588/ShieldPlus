# Local IPC contract
Versioned length-prefixed messages on authenticated Windows named pipe; bounded message size (proposed 1 MiB), request ID, version, typed operation and payload. Reject malformed, unknown version, unauthorized and oversized requests. No arbitrary commands, SQL, DLL path or shell strings.

Operations: GetHealth, StartScan(mode, scope), GetScan(job_id), PauseScan, ResumeScan, CancelScan, ListEvents(cursor, limit), ListQuarantine, Restore(id, conflict_policy), DeleteQuarantine(id), ListRules, ApplyRule(rule, expected_revision), PreviewCleanup, ExecuteCleanup(preview_id), ListUpdates, InstallUpdate(update_id), GetSettings, SetSetting(key, value, expected_revision).
Read access scoped by caller identity; admin authorization for global policy, restore/delete, firewall and install. Service validates paths/identity even if UI has picker. Destructive preview expires and binds user, scope, identity and revision. Events carry sequence and timestamp; reconnect with snapshot + gap detection. Error codes: Unauthorized, InvalidInput, Unsupported, Conflict, Busy, EngineUnavailable, PartialCoverage, Timeout, Internal. Health states: Healthy, Degraded, Disabled, Unknown, Unsupported; per capability coverage. Scan states queued/running/paused/cancelling/completed/partial/failed/cancelled. Verdict Clean/Detected/Suspicious/Unknown/Error; no implicit Clean. Contract changes additive or negotiated; tests for old client/new service and vice versa.


## Current Tauri Quick Scan slice (Revision 08)

The desktop shell currently exposes typed in-process Tauri commands; this is not the authenticated Windows named-pipe contract above.

- `get_last_scan() -> ScanReport | null` reads the newest persisted terminal Quick Scan report from the local SQLite store.
- `get_scan_history(page: u32) -> ScanHistoryPage` reads 25 metadata-only entries ordered newest-first; page indexes above 10,000 are rejected. Entries include stored mode, terminal status, timestamp, and actual counters. A zero detection count is not a Clean verdict.
- `get_scan_report(job_id: String) -> ScanReport | null` reads the bounded persisted report by ID using a parameterized SQLite query; the ID length is capped at 64 bytes.
- `start_quick_scan(onProgress) -> ScanReport` returns success only after its terminal report and findings are committed. A failed persistence operation returns `Internal`; progress events report measured scanner counters.
- `ScanFinding.engine` is `clamAv` or `yaraX`. Severity/confidence remain absent unless a scanner supplies verified values.
- These remain in-process desktop Tauri commands. The fixed history page size and typed entry/page structs do not add frontend database access or broaden Tauri capabilities.
- The app-data database is currently written by the unprivileged desktop process. Service ownership, pipe authentication, authorization, and reconnection remain required and block Sprint 1–3 acceptance.

## SCM process state (Revision 12)

`get_runtime_status` reads the local `ShieldPlusSecurityService` SCM entry with `CONNECT` and `QUERY_STATUS`. No Tauri permissions or request parameters are added. Running, stopped, paused, transitioning and absent states have distinct messages. Failed reads report unknown service state. The result is a snapshot when requested and provides process state only. Background scanning coverage stays unavailable even when SCM reports Running.

Authenticated scan commands, ownership and event subscriptions still require the versioned named-pipe contract at the top of this document.

## Revision 02 alignment
Canonical product feature IDs and business rules: [PRD](PRD.md); architecture and proposed ERD extensions: [ARCHITECTURE](ARCHITECTURE.md); [traceability](REQUIREMENTS_TRACEABILITY.md). Use [agent tool registry](AGENT_TOOLCHAIN.md), [revision workflow](REVISION_WORKFLOW.md) and [wireframe workflow](WIREFRAME_WORKFLOW.md) for current governance. Historical baseline remains intact; proposed schema/IPC additions require approved migration/change delta before implementation.

## Sprint 08–12 desktop commands

| Command | Output and limits |
|---|---|
| `get_ollama_inventory` | Discovered version, installation hint and eligible model metadata. |
| `chat_with_ollama` | Bounded streamed text and at most one typed, parameterless suggestion. One active request per desktop process. Cloud consent is per message. |
| `cancel_ollama_chat` | Cancels a matching active request ID. |
| `assistant_shortcut` | Maps a bounded bilingual shortcut to a suggestion. Never dispatches it. |
| `inspect_local_file` | Read-only SHA-256, bounded PE header metadata and offline embedded Authenticode status. Local fixed drive, 64 MiB file limit. |
| `get_device_sample` | One Windows CPU, memory and local capacity sample, with unavailable values explicit. |
| `get_software_inventory` | Up to 512 installed desktop app metadata records. |
| `get_integrity_baseline` | The main desktop window can read one current-user protected baseline. |
| `save_integrity_baseline`, `remove_integrity_baseline` | Explicit approval, current baseline revision check and atomic persistence. Saving verifies the file's reviewed hash again. |

These commands are desktop-only. Suggestions route to the existing service authorization and confirmation paths. The named-pipe protocol and schema remain on their existing versions.
