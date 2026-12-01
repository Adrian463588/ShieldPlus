# Revision 14 — Sprint 08–12 Expansion & Clean Crayon Release Candidate

Revision 14 implements and verifies **Sprints 08–12 (`E10-F01` through `E14-F06`)** on top of the merged Sprint 0–7 baseline (`main` @ `d3c81b8`), keeping Microsoft Defender, Secure Boot, HVCI, UAC, and existing Sprint 0–7 features fully intact.

## Scope & Feature IDs Covered
- **Sprint 08 (`E10-F01`–`E10-F06`)**: Local Ollama loopback runtime (`127.0.0.1:11434`, `no_proxy`, `Policy::none()`), live `/api/version` / `/api/tags` / `/api/ps` / `/api/show` probing, `OLLAMA_MODELS` awareness without raw blob inspection, existing model reuse without mandatory sign-in, opt-in consent-gated `/api/pull` with 2 GiB free-space guard, opt-in Cloud chat guidance (`ollama signin`), bounded `num_ctx` (`2048..=4096`), and single active stream concurrency lock.
- **Sprint 09 (`E11-F01`–`E11-F07`)**: Clean Crayon global bottom-right `AssistantDock`, EN + Bahasa Indonesia typed intent parser (`#[serde(deny_unknown_fields)]`), Ollama `tools` integration with graceful offline deterministic fallback, interactive confirmation cards for mutations, prompt-injection firewall, and Cloud-mode execution blocking.
- **Sprint 10 (`E12-F01`–`E12-F06`)**: Complete commit-pinned 10-repository audit, SQLite schema `user_version = 3` (`integrity_baseline`, `canary_state`, `correlated_threat`), user-authorized SHA-256 + Authenticode host baselines, alert-only synthetic canary decoys (zero credentials, zero process freezes), bounded PE parser + Win32 `WinVerifyTrust`/Catalog inspection, deduplicated cross-engine threat correlation, and explicit deferrals (`E12-F06`).
- **Sprint 11 (`E13-F01`–`E13-F06`)**: Opt-in Edge/Chrome HTTP `Cache_Data` (never passwords/cookies) & `SHQueryRecycleBinW`/`SHEmptyRecycleBinW` confirmed empty, hidden-item storage counters, startup `impactHint`, live Win32 + DXGI hardware telemetry (`CPU`, `RAM`, `GPU/VRAM`, fixed disks, truthful `Temp=Unknown`), and 500-app HKLM/HKCU publisher-enriched software inventory.
- **Sprint 12 (`E14-F01`–`E14-F06`)**: FigCraft Clean Crayon v2 (`145` nodes, `100.0` score), Playwright `320`–`1440px` + Light/Dark + Escape focus restore QA, RTX 2060 Ollama latency & concurrent scan contention benchmarks, updated `672`-package SPDX-2.3 SBOM, NSIS setup `.exe` (`9.43 MiB`) install/upgrade/uninstall smoke, canonical docs refresh, and OpenSpec delta (`openspec/changes/sprint-08-12-ai-expansion/`).

## Change Log
- `crates/shieldplus-contracts`: Added `src/{ai,security_intel}.rs`; extended `utilities.rs` & `ipc.rs` with backward-compatible `#[serde(default)]` additions.
- `crates/shieldplus-windows`: Added `src/inspect.rs` (bounded PE + `WinVerifyTrust`/Catalog), `fs::is_hidden_file`, `system::query_hardware_metrics`, `query_recycle_bin`, `empty_recycle_bin`, `read_installed_software_detailed`, and startup `impact_hint`.
- `crates/shieldplus-storage`: Migrated SQLite schema to `user_version = 3` (`integrity_baseline`, `canary_state`, `correlated_threat`), preserving v1/v2 data.
- `crates/shieldplus-service`: Added `handlers/security_ops.rs`, extended `utilities_ops.rs`, enforced `EmptyRecycleBin { confirmed: false }` in `auth.rs`, and hooked correlation/canary triggers in `state.rs` & `monitors.rs`.
- `apps/desktop/src-tauri`: Added loopback-locked `ollama.rs` + EN/ID firewall `assistant.rs` and wired Sprint 08–11 Tauri commands cleanly.
- `apps/desktop/src`: Added `AssistantDock.tsx`, updated `SettingsView.tsx` (Ollama setup), `ProtectionView.tsx` (`Integrity & Inspector` tab), `UtilitiesView.tsx` (`Hardware & Software` tab, Recycle/Cache toggles, hidden badges), `App.tsx`, `api.ts`, and `styles.css`.
- `design/`, `scripts/`, `docs/`: Updated `clean-crayon-v2.figcraft` (`145` nodes) + overview PNG, made `generate-sbom.mjs` / `build-release.ps1` target `Revision_14` non-destructively, updated canonical specs & traceability.

## Revision Artifacts
- [TOOLCHAIN.md](TOOLCHAIN.md) · [REPOSITORY_AUDIT.md](REPOSITORY_AUDIT.md) · [TEST_RESULTS.md](TEST_RESULTS.md) · [SECURITY_REVIEW.md](SECURITY_REVIEW.md) · [ACCEPTANCE.md](ACCEPTANCE.md) · [HANDOFF.md](HANDOFF.md)
- Evidence: [SHA256SUMS.txt](evidence/SHA256SUMS.txt) · [sbom-spdx.json](evidence/sbom-spdx.json) · [LICENSE-THIRD-PARTY.md](evidence/LICENSE-THIRD-PARTY.md) · [ollama-rtx2060-benchmark.txt](evidence/ollama-rtx2060-benchmark.txt) · [native-runtime-metrics.txt](evidence/native-runtime-metrics.txt) · [screenshots](evidence/screenshots/assistant-open-1440.png)
