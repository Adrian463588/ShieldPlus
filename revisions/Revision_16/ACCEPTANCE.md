# Revision 16 — Sprint 14 Acceptance Matrix (`v0.1.0-alpha.4`)

| ID | Requirement | Verification Evidence | Status |
|---|---|---|---|
| `E16-F01` | Version-scoped per-user Named Pipe (`-v0_1_0-alpha_4`), auto-connect on startup, idempotent duplicate active scan focus, 4 concurrent scans & panic-safe worker cleanup | `service_integration` (`sprint14_versioned_pipe_and_idempotent_multi_scan_never_block_user`), `native-runtime-metrics.txt` (`DuplicateScanFocusIdempotent: true`, `MaxConcurrentActiveScansObserved: 2`) | **VERIFIED** |
| `E16-F02` | Windows Firewall wildcard (`*`) COM fix, inbound/outbound port validation, typed non-shell native UAC (`ShellExecuteExW("runas")`) helper, live Windows rule SQLite reconciliation & UI protocol/port/Browse `.exe`/toggle/quick-block controls | `windows_adapters` (`sprint14_firewall_normalization_port_validation_and_arg_quoting`), `shieldplus-service` unit (`parses_typed_elevated_firewall_and_hosts_cli_strictly`), `api.test.ts`, live `GetNetworkOverview` (`49 ms`, 3 profiles, 128 sockets) | **VERIFIED** |
| `E16-F03` | Fast Ollama `/api/tags` capability discovery on mount, `"think": false` for thinking models (`gemma4:e2b`), 90s per-chunk read timeout, HTTP 400 fallback without `tools`/`think`, inline model switcher & rich real-data action summaries | `shieldplus-desktop` (`sprint14_ollama_fast_tags_think_false_400_fallback_and_rich_summaries`), live Ollama `gemma4:e2b` (`88 ms` warm), Vitest (`8 passed`) | **VERIFIED** |
| `E14-F05` | Production EV Authenticode code signing | No EV certificate / HSM configured | **BLOCKED** |
