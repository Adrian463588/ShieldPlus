# Revision 16 — Root Cause Audit (`Sprint 14`, `v0.1.0-alpha.4`)

## Empirical Findings (Windows 11 x64 `NT 10.0.26300.0`)

1. **Issue 1 — Persistent `"Another scan job is already in progress."` error**
   - Process inspection showed `shieldplus-service.exe` (PID `27552`, older `target\release\shieldplus-service.exe`) still owning `\\.\pipe\ShieldPlusUser-<SID>` when `target\release-alpha3\release\shieldplus-desktop.exe` started.
   - Because `user_session_pipe_name()` was unversioned, newer desktop versions connected blindly to the stale older service (which used the pre-Sprint-13 single-scan slot and returned `"Another scan job is already in progress."`).
   - Additionally, re-clicking an active scan mode from Dashboard returned `ApiErrorCode::Busy` instead of focusing the running job, and `execute_scan_job` lacked an unwind drop guard.
2. **Issue 2 — Firewall rule creation/management non-functional**
   - `FirewallView.tsx` defaulted `applicationPath` to `"*"`, which `apply_owned_firewall_rule` passed to `INetFwRule::SetApplicationName("*")` (invalid COM argument in Windows Firewall; wildcard requires omitting `SetApplicationName`).
   - Non-elevated `--local-session` callers were rejected by `auth.rs` with no interactive UAC elevation path; `build_network_overview` did not import/reconcile live Windows `"ShieldPlus - "` rules into SQLite; `FirewallView.tsx` lacked protocol/port fields, `.exe` browse button, enable/disable toggle, and quick block from active connections.
3. **Issue 3 — AI Chatbot timeouts, delays, and uninformative action output**
   - Live probe against local Ollama `v0.40.19` (`127.0.0.1:11434`) showed `gemma4:e2b` timing out after `30,136 ms` on cold start and emitting 322 hidden `"thinking"` frames (`content: ""`) taking `2,971 ms` warm, whereas setting `"think": false` returned valid chat/tool output in `356 ms` warm.
   - `discover_ollama_at` ignored `capabilities` returned by `/api/tags`, issuing up to 16 sequential `/api/show` requests per chat turn, and `App.tsx` skipped discovery on initial mount.
   - Read-only action execution in `assistant.rs` and `AssistantDock.tsx` dropped structured `ServiceReply` payloads and only rendered static strings such as `"Hardware metrics retrieved"`.
