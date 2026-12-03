# Sprint 14 — Multi-Scan Pipe Isolation, Firewall Elevation & AI Chatbot Reliability

- Identifier: `sprint-14-scan-firewall-ai-repair`
- Base Commit: `main` @ `5f6e922` (`v0.1.0-alpha.3`)
- Target Version: `0.1.0-alpha.4`

## Problem Statement

1. **`E16-F01` (Scan stuck/blocked with `"Another scan job is already in progress."`)**:
   - Unversioned local-session pipe `\\.\pipe\ShieldPlusUser-<SID>` allowed newer desktop builds to connect silently to a stale older `shieldplus-service.exe` still running from an earlier version (`v0.1.0-alpha.2` PID holding a stuck single-slot scan).
   - Clicking an already-running scan mode from Dashboard returned a red error banner instead of smoothly focusing the active scan job; worker threads lacked an unwind drop guard to guarantee `active_scans` cleanup.
2. **`E16-F02` (Firewall rules fail to apply/manage)**:
   - `FirewallView.tsx` defaults `applicationPath` to `"*"`, while `apply_owned_firewall_rule` passed `"*"` straight to `INetFwRule::SetApplicationName`, causing Windows Firewall COM (`E_INVALIDARG`) failure.
   - Standard (non-elevated) `--local-session` users hit hard `Unauthorized` errors on every Firewall/hosts write with no native UAC elevation path; `build_network_overview` did not reconcile live Windows `"ShieldPlus - "` rules into SQLite; UI lacked protocol/port inputs, `.exe` picker, enable/disable toggle, and quick block from active connections.
3. **`E16-F03` (AI Chatbot timeouts, stalls, and bare action summaries)**:
   - Ollama `0.40.19` models (`gemma4:e2b`, `qwen3-*`, `qwythos-*`) emit `"thinking"` tokens with empty `"content"` by default unless `"think": false` is passed, causing 30–60s cold-start/thinking timeouts against the 60s total request timeout.
   - `discover_ollama_at` ran up to 16 sequential `/api/show` calls on every chat turn instead of reading `capabilities` from `/api/tags`, and `App.tsx` did not run discovery on mount.
   - Read-only assistant actions returned generic labels (`"Hardware metrics retrieved"`) without rendering real metrics/cleanup/scan/firewall values; HTTP 400 from unsupported `tools`/`think` failed hard without plain-chat fallback.
