# Revision 18 — Test Results (`v0.1.0-alpha.6`)

## 1. Automated Rust & Frontend Suites (Post Final Code Edit)
- `rtk cargo fmt --all -- --check`: **PASS** (exit `0`)
- `rtk cargo clippy --workspace --all-targets --locked -- -D warnings`: **PASS** (`No issues found`, exit `0`)
- `rtk cargo test --workspace --locked`: **PASS** (`65 passed, 0 failed, 5 ignored` across 19 test targets, exit `0`)
  - `shieldplus-storage::storage_integration`: includes `smart_cache_bulk_batch_upsert_and_map_lookup` (`PASS`)
  - `shieldplus-scanner::clamav_tests`: includes `run_scan_process_emits_keepalive_heartbeat_while_waiting_for_stdout` (`PASS`)
  - `shieldplus-scanner::scanner_pipeline_tests`: includes `partial_scan_caches_verified_clean_files_and_batches_clamav_above_5000` (`PASS`)
  - `shieldplus-desktop::ai_tests`: includes `warm_ollama_model_rejects_non_loopback_and_succeeds_for_loopback` (`PASS`)
- `rtk npm --prefix apps/desktop run typecheck`: **PASS** (exit `0`)
- `rtk npm --prefix apps/desktop run lint`: **PASS** (exit `0`)
- `rtk npm --prefix apps/desktop run test`: **PASS** (`9/9` tests across 2 files, exit `0`)
- `rtk npm --prefix apps/desktop run build`: **PASS** (exit `0`)

## 2. Release Build & Bundle Verification (`0.1.0-alpha.6`)
- `.\scripts\build-release.ps1 -EvidenceDirectory target/release-evidence -ProductVersion '0.1.0-alpha.6'`: **PASS** (`exit 0`)
- `node .\scripts\generate-sbom.mjs target/release-evidence '0.1.0-alpha.6'`: **PASS** (`672` packages)
- Artifacts produced & checksummed (`revisions/Revision_18/evidence/SHA256SUMS.txt`):
  - `shieldplus-desktop.exe`: `15,150,080` bytes (SHA-256 `4374b314...`)
  - `shieldplus-service.exe`: `29,198,336` bytes (SHA-256 `b8a9f3b3...`)
  - `ShieldPlus_0.1.0-alpha.6_x64-setup.exe`: `10,064,515` bytes (SHA-256 `145746ce...`)
  - `ShieldPlus_0.1.0-alpha.6_x64-portable.zip`: `14,431,274` bytes (SHA-256 `ffc002ab...`)

## 3. Live Windows 11 Host Runtime & Playwright UI Verification
- PE manifest verified on `shieldplus-desktop.exe`: `requestedExecutionLevel level="requireAdministrator"`; non-elevated `CreateProcess` rejected with Win32 error `740`.
- Live named pipe `ShieldPlusUser-...-v0_1_0-alpha_6`:
  - Concurrent `Quick` + `Custom` scans both accepted immediately; `Quick` discovered `29,440` files in 18s active traversal (~5.4x faster than `alpha.5`); `Custom` entered `Running` in 1s (`YARA-X` 24/412 -> 207/412) then emitted live `ClamAV` DB-load heartbeats (`batch 1/1 · 1s..15s`) before streaming ClamAV scan counts; Pause/Resume/Cancel verified (`cancel_quick_ms=4`, `cancel_custom_ms=1`, `remaining_active=0`).
  - Firewall profiles read live from `INetFwPolicy2` (`domain=True,private=True,public=True`).
- Local Ollama (`gemma4:e2b` at `127.0.0.1:11434`): `warm_ollama_model_at` prewarm completed cleanly (`45,349 ms`), subsequent chat replied in **`451 ms`**.
- Playwright (`msedge` headless): `pw_errors=0`, `overflow_375=0` across `ui-dashboard-1440.png`, `ui-scan-1440.png`, `ui-firewall-1440.png`, `ui-assistant-1440.png`, `ui-scan-375.png`.
