# Sprint 15 — Mandatory UAC Admin Launch, Streaming Smart-Cache Scans, Firewall Repair & AI Chatbot Reliability

- Identifier: `sprint-15-uac-scan-firewall-ai`
- Base Commit: `main` @ `13474b8` (`v0.1.0-alpha.4`)
- Target Version: `0.1.0-alpha.5`

## Problem Statement

1. **`E17-F01` (Missing UAC / Administrator launch manifest on `shieldplus-desktop.exe`)**:
   - Clicking `shieldplus-desktop.exe` launches without Windows UAC (`requireAdministrator`), causing `shieldplus-desktop.exe` and spawned `shieldplus-service.exe --local-session` to execute under a split standard token unless elevated manually.
   - `RuntimeStatus` does not report whether the active service process holds an elevated Administrator token, and `LocalSession` named-pipe SDDL relies on `OW` which equals `Administrators` (`BA`) rather than explicitly permitting the owning user SID when running elevated.
2. **`E17-F02` (Scan stalls in `Preparing` on large Smart Cache trees, concurrency cap mismatch & disconnected tray quick scan)**:
   - When `Smart scan cache` is enabled (the default in Scan view), `run_scan_pipeline` hashes all discovered files (exceeding 130,000 files on typical user folders) during `Preparing` before entering `Running`, causing the UI to linger at `0` scanned files for minutes.
   - `DashboardView.tsx` and `ScanView.tsx` cap active scan buttons at `3` jobs despite the service supporting `4` (`MAX_CONCURRENT_SCANS = 4`), and the tray `Quick scan` menu invokes `StartScan` without starting the local session service if disconnected.
3. **`E17-F03` (Windows Firewall rule validation, error classification & profile controls)**:
   - `network_privacy_ops.rs` maps every `apply_owned_firewall_rule`, `remove_owned_firewall_rule`, and `rollback_owned_firewall_rules` COM error to `ApiErrorCode::Unauthorized`, triggering redundant UAC elevation helpers even for invalid paths/ports (`InvalidInput`), and `normalize_firewall_application_path` does not strip surrounding quotes or verify explicit executable paths before calling COM.
   - Turned-off Windows Firewall profiles have no single-click safe enablement control in `FirewallView.tsx`.
4. **`E17-F04` (AI Chatbot Ollama discovery bottleneck, partial thinking fallback & service auto-start)**:
   - `discover_ollama_at` performs up to 16 sequential `/api/show` HTTP POST calls under a 4-second client timeout on every drawer open and chat turn and skips model index 16+, potentially leaving `disable_thinking = false` (`>38s` cold/thinking latency on `gemma4:e2b`).
   - HTTP 400 fallback in `stream_ollama_chat_at` drops both `tools` and `think: false` at once, discarded/empty tool turns with no `deterministic` match leave blank assistant bubbles, and `execute_assistant_action` does not start `shieldplus-service` if disconnected or allow >12s for slow read-only maintenance queries.
