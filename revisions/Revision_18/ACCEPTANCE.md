# Revision 18 — Sprint 16 Acceptance Matrix (`v0.1.0-alpha.6`)

| ID | Requirement | Verification Evidence | Status |
|---|---|---|---|
| `E18-F01` | Single-pass directory discovery, immediate `Running` transition, transactional SQLite Smart Cache batching & partial-scan clean-file persistence | `storage_integration` (`smart_cache_bulk_batch_upsert_and_map_lookup`), `scanner_pipeline_tests` (`partial_scan_caches_verified_clean_files_and_batches_clamav_above_5000`), live Quick Scan benchmark (`29,440` discovered in 18s vs `4,550` in 15s on `alpha.5`) | **VERIFIED** |
| `E18-F02` | `15,000`-file ClamAV batching, 500ms DB-load keepalive heartbeat & two-phase progress weighting | `clamav_tests` (`run_scan_process_emits_keepalive_heartbeat_while_waiting_for_stdout`), live concurrent Downloads scan (`1s..20s` showing `YARA-X 50%` -> `ClamAV DB load heartbeat 1s..15s` -> `Scanning` -> `cancel_custom_ms=1`) | **VERIFIED** |
| `E18-F03` | `10s` cold pipe startup window, Ollama `keep_alive: "10m"`, `150s` chat read timeout & non-blocking model prewarm | `ai_tests` (`warm_ollama_model_rejects_non_loopback_and_succeeds_for_loopback`), `api.test.ts` (`ollamaWarmModel`), live `gemma4:e2b` prewarm (`45,349 ms`) -> warm reply (`451 ms`) | **VERIFIED** |
| `E18-F04` | `v0.1.0-alpha.6` NSIS installer + portable ZIP release packaging, live Windows 11 verification & Revision 18 evidence | `build-release.ps1` + `generate-sbom.mjs` (`ShieldPlus_0.1.0-alpha.6_x64-setup.exe`, `ShieldPlus_0.1.0-alpha.6_x64-portable.zip`, `SHA256SUMS.txt`, `sbom-spdx.json`), PE `requireAdministrator` (`WinError=740`), Playwright `pw_errors=0`, `overflow_375=0` | **VERIFIED** |
| `E14-F05` | Production EV Authenticode code signing | No EV certificate / HSM configured | **BLOCKED** |
