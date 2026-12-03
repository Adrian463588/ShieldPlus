# OpenSpec Delta — Sprint 15 (`uac-scan-firewall-ai`)

## Scenarios & Acceptance Criteria

### `E17-F01` — Mandatory UAC Administrator Elevation & Elevation Telemetry
- **Given** a release build of `shieldplus-desktop.exe` for Windows x64
- **When** embedded Win32 resources are inspected
- **Then** the executable manifest includes `Microsoft.Windows.Common-Controls` v6.0.0.0 and `<requestedExecutionLevel level="requireAdministrator" uiAccess="false" />`.
- **Given** a debug `cargo test` build
- **When** unit and integration tests run
- **Then** tests remain non-elevated (`asInvoker` default) so the test suite executes without Win32 error 740, while `RuntimeStatus.serviceElevated` truthfully reports `shieldplus_windows::pipe::is_current_process_admin()` and the `LocalSession` named-pipe SDDL explicitly permits `SY`, `BA`, and the current user SID.

### `E17-F02` — Streaming Smart-Cache Scan Progress, `4`-Job Parity & Tray Auto-Start
- **Given** a `ScanRequest` with `useSmartCache: true` across a large folder tree
- **When** `run_scan_pipeline` completes fast path discovery and metadata inspection
- **Then** it enters `ScanJobStatus::Running` immediately and checks Smart Cache hashes inline per file in a single read pass so `scannedFiles`, `cachedFiles`, and percentage progress update smoothly from the first file.
- **Given** up to `3` active scans in the UI
- **When** the user launches a fourth distinct scan from Dashboard or Scan view
- **Then** the UI button remains enabled up to `activeScans.length < 4` matching `MAX_CONCURRENT_SCANS`, and tray `Quick scan` calls `start_local_session_service()` before `StartScan`.

### `E17-F03` — Windows Firewall Rule Validation, Clean Error Mapping & Safe Profile Enablement
- **Given** a firewall rule draft with quoted path `"C:\Windows\notepad.exe"` or invalid missing path `not-a-path`
- **When** submitted through service RPC
- **Then** surrounding quotes are stripped, non-existent/non-absolute program paths fail fast with `ApiErrorCode::InvalidInput` rather than `Unauthorized`, and COM `E_ACCESSDENIED` still maps to `Unauthorized` (triggering native `"runas"` fallback only when non-elevated).
- **Given** an `Off` Windows Firewall profile (`Domain`, `Private`, or `Public`) while running connected
- **When** the user clicks `Turn on` on that profile chip
- **Then** ShieldPlus enables only that firewall profile via `INetFwPolicy2` (never disabling any profile), persists an activity log event, and refreshes profile status truthfully.

### `E17-F04` — AI Chatbot Reliability (`gemma4:e2b` / `qwen3` / Offline Fallback)
- **Given** a local Ollama instance hosting 17+ models where `/api/tags` omits `capabilities`
- **When** `assistant_chat` selects a model
- **Then** `/api/show` is checked selectively for loaded/priority models and explicitly for the chosen model without 16 blocking sequential round-trips, `think: false` is sent whenever `"thinking"` capability or thinking model family matches, HTTP 400 drops `tools` before dropping `think: false`, empty discarded tool turns retry plain chat automatically instead of emitting a blank bubble, and `execute_assistant_action` auto-starts the local service and applies >=45s timeout for slow maintenance operations.
