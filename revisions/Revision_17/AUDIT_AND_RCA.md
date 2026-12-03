# Revision 17 — Root Cause Analysis (`v0.1.0-alpha.5`)

## 1. Host Process & Binary Launch Investigation
- Host process inspection found stale `0.1.0-alpha.2` (`target\release\`) and `0.1.0-alpha.3` (`target\release-alpha3\release\`) tray processes still resident in user memory while no NSIS install was registered under Uninstall keys.
- Byte inspection of `shieldplus-desktop.exe` confirmed `apps/desktop/src-tauri/build.rs` previously called bare `tauri_build::build()` with no `<requestedExecutionLevel>`, so launching `shieldplus-desktop.exe` did not trigger a Windows UAC Administrator prompt.
- Pipe SDDL for `LocalSession` (`D:(A;;GA;;;SY)(A;;GA;;;OW)`) defaults `OW` to `BUILTIN\Administrators` when created under an elevated token without explicitly permitting `BA` and the owning user SID.

## 2. Scan Concurrency & Smart-Cache Preparing Bottleneck
- Quick Scan default targets (`Downloads`, `Desktop`, `Documents`, `TEMP`, `Startup`) enumerated >133,000 files on the development workstation. Because `ScanView.tsx` enables `useSmartCache` by default, `run_scan_pipeline` hashed all discovered files synchronously during `Preparing` (`scannedFiles = 0`) before YARA/ClamAV started.
- UI tiles in `DashboardView.tsx` and `ScanView.tsx` disabled scan buttons at `>= 3` while `ServiceContext` allows `MAX_CONCURRENT_SCANS = 4`, and tray `Quick scan` skipped `start_local_session_service()`.

## 3. Windows Firewall Validation & Error Mapping
- `apply_firewall`, `delete_firewall`, and `rollback_firewall` mapped any Windows COM error to `ApiErrorCode::Unauthorized`, re-triggering `"runas"` UAC even for bad/non-existent program paths (`E_INVALIDARG`), and `normalize_firewall_application_path` did not unwrap quoted paths (`"C:\...\app.exe"`).
- Turned-off Windows Firewall profiles could be inspected only read-only with no safe action in `FirewallView.tsx` to re-enable protection.

## 4. Ollama AI Chatbot Live Diagnostics (`gemma4:e2b`)
- Live probes against `127.0.0.1:11434` (`/api/tags` returning 17 local models) measured `38.61s` (`1,631` hidden thinking chars) on default `gemma4:e2b` vs `2.95s` (chat) and `0.46s` (tool call) when `"think": false` is sent.
- `collect_ollama_models` probed `/api/show` sequentially up to index 16 inside a 4s timeout client, leaving later models without `capabilities`, while `stream_ollama_chat_at` dropped both `tools` and `think` together on HTTP 400 and `assistant_chat` could emit an empty bubble when a discarded tool call yielded empty `content` without deterministic intent match.
- `execute_assistant_action` called `call_service` directly with a flat 12s timeout without ensuring the local session service was running.
