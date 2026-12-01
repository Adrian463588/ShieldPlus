# ShieldPlus Sprint 08–12 Implementation Plan

> **For agentic workers:** Follow RED-GREEN-KEEP TDD, Ponytail minimal diffs, and preserve all Sprint 0–7 features.

**Goal:** Deliver Sprint 08–12 (`E10-F01`..`E14-F06`) covering local Ollama discovery/chat/pull/cloud-opt-in, bilingual EN/ID Action Assistant w/ confirmation cards, audited 10-repo security expansion (Integrity Baseline, Canary decoys, static PE + Authenticode inspection, alert correlation), Win32 hardware/Recycle Bin/browser-cache/software health, Clean Crayon v2 UI updates, live RTX 2060 benchmarks, and verified NSIS setup `.exe`.

**Architecture:** Unprivileged Tauri desktop owns loopback HTTP (`127.0.0.1:11434`) to Ollama; privileged `shieldplus-service` remains sole SQLite writer and OS executor.

## Sequential Tasks
1. **Contracts (`crates/shieldplus-contracts`)**: TDD roundtrip & validation tests for `ai.rs`, `security_intel.rs`, `utilities.rs`, `ipc.rs`.
2. **Win32 Adapters (`crates/shieldplus-windows`)**: TDD tests then `inspect.rs` (PE + `WinVerifyTrust`/`CryptQueryObject`), `query_hardware_metrics`, `query_recycle_bin`/`empty_recycle_bin`, `read_installed_software_detailed`, hidden-file storage visibility.
3. **Persistence & Service (`crates/shieldplus-storage`, `crates/shieldplus-service`)**: `migrate_v3`, `security_ops.rs`, `utilities_ops.rs`, correlation hooks in `scan_ops.rs`, strict confirmation guard in `auth.rs`.
4. **Ollama & Assistant Backend (`apps/desktop/src-tauri`)**: Loopback `ollama.rs` + EN/ID typed `assistant.rs` w/ prompt-injection & cloud-mutation barriers, wired into `backend.rs` + `main.rs`, tested offline with mock server + online against live `127.0.0.1:11434` (`gemma4:e2b`).
5. **FigCraft + Clean Crayon UI (`design/`, `apps/desktop/src/`)**: Regenerate v2 `.figcraft` + PNG, build `AssistantDock`, `SettingsView` Ollama card, `ProtectionView` Advanced tab, `UtilitiesView` Hardware/Recycle/Software, Vitest + Playwright verification.
6. **Release & Revision 14**: Live RTX 2060 benchmarks, full suite (`fmt`, `clippy`, `test`, `vitest`, `playwright`), `generate-sbom.mjs`, `build-release.ps1` NSIS `.exe`, update canonical docs & `revisions/Revision_14/`.
