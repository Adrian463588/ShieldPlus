# Design — Sprint 08–12 AI Assistant, Security Expansion, Maintenance & Release

## Architectural Boundaries

1. **Ollama Client & Intent Router (`apps/desktop/src-tauri/src/{ollama,assistant}.rs`)**:
   - Loopback-only HTTP client (`reqwest` 0.13.5 w/ `default-features = false`, `json` only, `.no_proxy()`, `.redirect(Policy::none())`, explicit connect + request timeouts).
   - Endpoints: `GET /api/version`, `GET /api/tags`, `GET /api/ps`, `POST /api/show`, streaming NDJSON `POST /api/chat` over `tauri::ipc::Channel`, opt-in `POST /api/pull`, explicit opt-in Cloud connectivity test & chat.
   - `num_ctx` bounded to `2048..=4096`; maximum 1 active streaming chat per session with atomic cancellation handle.
   - Bilingual EN + ID `AssistantIntent` parser with `#[serde(deny_unknown_fields)]`: parses deterministic slash/natural intents or structured Ollama tool/JSON proposals, rejects prompt injection (`ignore previous instructions`, credential exfiltration, arbitrary shell/SQL, unapproved destructive flags), classifies Read-only vs Mutating, and requires explicit UI confirmation card before any mutation (`StartScan`, `RunFreshclamUpdate`, `PreviewCleanup`, `ExecuteCleanup`, `EmptyRecycleBin`, `SetStartupItemEnabled`, `CheckIntegrityBaselines`, `CheckWindowsUpdates`).
   - Mutating actions are blocked when Cloud mode is active (`E11-F07`).

2. **Contracts & Storage (`crates/shieldplus-contracts`, `crates/shieldplus-storage`)**:
   - New contract modules `ai.rs` and `security_intel.rs`; backward-compatible `#[serde(default)]` additions to `utilities.rs` and `ipc.rs`.
   - `CURRENT_SCHEMA_VERSION = 3` (`migrate_v3`): adds `integrity_baseline`, `canary_state`, and `correlated_threat` tables inside an `IMMEDIATE` transaction while preserving `v1`/`v2` tables untouched.

3. **Win32 Security & Maintenance Adapters (`crates/shieldplus-windows`)**:
   - `src/inspect.rs`: bounds-checked DOS/NT/COFF/Optional PE header + section parser (`no unwrap`, max 64 sections, max 16 MiB bounded header read) paired with `WinVerifyTrust` (`WINTRUST_ACTION_GENERIC_VERIFY_V2`, `WTD_REVOCATION_CHECK_NONE` offline-safe mode + optional online info) and `CryptQueryObject`/`CertGetNameStringW` publisher extraction.
   - `src/system.rs`: `query_hardware_metrics()` (`GlobalMemoryStatusEx`, `GetSystemTimes` delta, `CreateDXGIFactory1` DXGI adapter name + dedicated VRAM, `GetDiskFreeSpaceExW` across fixed drives; CPU/GPU temperature explicitly marked `Unknown` when no verified WMI thermal zone/vendor API is available); `query_recycle_bin()` / `empty_recycle_bin()` via `SHQueryRecycleBinW` / `SHEmptyRecycleBinW`; `read_installed_software_detailed()` enriching `Publisher` + `InstallDate` + `EstimatedSizeKb` from HKLM/HKCU Uninstall keys.
   - `src/fs.rs`: hidden-attribute (`FILE_ATTRIBUTE_HIDDEN`) tracking on directory analysis without unrequested mutation.

4. **Service Orchestration (`crates/shieldplus-service`)**:
   - `handlers/security_ops.rs`: manages Integrity Baseline approval/removal/verification (`E12-F02`), safe alert-only synthetic canary directory setup (`E12-F03`), bounded PE inspection (`E12-F04`), correlated alert queries & timeline enrichment (`E12-F05`), and static 10-repository audit metadata (`E12-F01`).
   - `handlers/utilities_ops.rs`: option-scoped cleanup preview (`include_recycle_bin`, `include_browser_cache`), confirmation-gated `EmptyRecycleBin` (enforced in `auth.rs`), hardware telemetry & publisher-enriched software inventory.

5. **Clean Crayon v2 UI (`apps/desktop/src/`)**:
   - Preserve existing 8 sidebar entries (`dashboard`, `protection`, `scan`, `firewall`, `privacy`, `utilities`, `activity`, `settings`) and language/theme system.
   - Global bottom-right `AssistantDock` launcher button (`44x44px`, Clean Crayon pill) toggling docked/overlay drawer (`380px` desktop, modal overlay w/ focus trap & Escape `<1024px`).
   - `ProtectionView` gains an `Advanced` tab (Baselines, Canary decoys, PE inspector, Correlated findings, Repo Audit reference drawer); `UtilitiesView` gains `Hardware` tab + Recycle Bin / opt-in browser cache toggles + publisher metadata; `SettingsView` gains `AI Assistant (Ollama)` setup/model/download/cloud-opt-in card.
