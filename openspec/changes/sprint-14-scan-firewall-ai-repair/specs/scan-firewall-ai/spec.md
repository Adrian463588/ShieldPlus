# OpenSpec BDD Specification — `scan-firewall-ai` (`E16-F01`..`E16-F03`)

## Invariants

1. Never disable or weaken Microsoft Defender, UAC, Secure Boot, HVCI, or Windows Firewall.
2. Named-pipe `authorize_operation` strictly enforces Windows caller identity and admin privileges (`!caller.is_admin => Unauthorized`).
3. Elevated Firewall/hosts helper invokes ONLY sibling `shieldplus-service.exe` via Win32 `ShellExecuteExW("runas")` with strictly typed allowlisted CLI flags (zero shell/PowerShell/cmd invocation) and touches ONLY `"ShieldPlus - "` rules (`Grouping == "ShieldPlus"`).
4. Ollama integration strictly enforces loopback HTTP endpoints (`127.0.0.1`, `localhost`, `[::1]`) and interactive confirmation for all mutating AI actions.

## BDD Acceptance Scenarios

### `E16-F01` — Versioned Service Pipe & Multi-Scan Queue
- **Given** an older `shieldplus-service.exe` is listening on an unversioned pipe
- **When** `v0.1.0-alpha.4` desktop starts
- **Then** desktop connects/spawns its versioned per-user pipe `\\.\pipe\ShieldPlusUser-<SID>-v0_1_0-alpha_4` (never hijacking a mismatched service), allows up to 4 concurrent distinct scans (Quick/Full/Custom), focuses an existing job instead of throwing an error when re-clicking the same active scan mode+targets, and guarantees `active_scans` cleanup on thread exit/unwind.

### `E16-F02` — Windows Firewall Policy & UAC Elevation
- **Given** a user adds/toggles/deletes/rolls back a ShieldPlus-owned Windows Firewall rule (`appPath="*"` or specific `.exe`, `ANY`/`TCP`/`UDP`, optional port)
- **When** applied from an elevated session or via native Windows UAC (`runas` on `shieldplus-service.exe`)
- **Then** `"*"` omits `SetApplicationName` cleanly, Outbound sets `SetRemotePorts` and Inbound sets `SetLocalPorts`, UAC cancellation returns a non-fatal cancelled message, and `GetNetworkOverview` reconciles live `"ShieldPlus - "` Windows rules with SQLite.

### `E16-F03` — Responsive Local AI Chatbot (Ollama)
- **Given** Ollama is running on `127.0.0.1:11434` with thinking-capable models (e.g. `gemma4:e2b`) or non-tool models (`gemma3:1b`)
- **When** the user opens ShieldPlus and chats or triggers an action (EN or ID)
- **Then** discovery parses `/api/tags` `capabilities` in one call on mount, selects loaded -> recommended (`gemma4:e2b`) -> compatible local model, sends `"think": false` for thinking models, uses a 90s per-chunk read timeout, retries without `tools`/`think` on HTTP 400, and displays human-readable real telemetry/scan/cleanup/firewall data in chat replies.
