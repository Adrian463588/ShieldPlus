# Sprint 15 Tasks (`v0.1.0-alpha.5`)

- [x] **Phase 1 (Root-Cause Audit & OpenSpec Baseline)**: Confirm running host binaries/locks, Ollama `gemma4:e2b` live schema behavior, named-pipe SDDL ownership behavior, Smart Cache stall, and Firewall error mapping; write OpenSpec & `Revision_17` docs.
- [x] **Phase 2 (RED Tests First)**: Write failing unit/integration tests for normalized firewall paths + error mapping, Smart Cache inline streaming progress, `RuntimeStatus.serviceElevated`, and AI empty-bubble/HTTP-400/thinking fallback.
- [x] **Phase 3 (GREEN Fixes — `E17-F01`..`E17-F04`)**:
  - [x] `E17-F01`: Embed `requireAdministrator` release manifest in `apps/desktop/src-tauri/build.rs`, expose `serviceElevated` on `RuntimeStatus`, add explicit user SID to `LocalSession` named-pipe SDDL.
  - [x] `E17-F02`: Stream Smart Cache checks inside `run_yara_phase` without blocking `Preparing`, align `DashboardView`/`ScanView` concurrency limit to `4`, auto-start local service on tray Quick Scan.
  - [x] `E17-F03`: Harden `normalize_firewall_application_path`, separate `InvalidInput` vs `Unauthorized` in `network_privacy_ops.rs`, add safe `EnableFirewallProfile` support + `FirewallView.tsx` controls.
  - [x] `E17-F04`: Fix `/api/show` latency & model capability check for 17+ models, keep `think: false` on HTTP 400 fallback, retry plain chat on empty discarded tool turns, bound `num_predict`, auto-start local service in `execute_assistant_action`, and improve `AssistantDock` loading/error UI.
- [ ] **Phase 4 (`0.1.0-alpha.5` Release Verification, CI, Merge & GitHub Release)**:
  - [x] Bump version to `0.1.0-alpha.5`, pass `cargo fmt`, `cargo clippy`, `cargo test`, frontend `typecheck`/`lint`/`test`/`build`, build NSIS `.exe` + portable `.zip` + SBOM, inspect embedded UAC manifest in `shieldplus-desktop.exe`, verify live portable elevated service + Firewall + Ollama `gemma4:e2b` + Playwright UI.
  - [ ] Update `README.md`, `docs/RELEASE.md`, `docs/REQUIREMENTS_TRACEABILITY.md`, `revisions/Revision_17/`, push `fix/sprint-15-uac-scan-firewall-ai`, open PR, pass all CI checks, merge to `main`, tag & publish `v0.1.0-alpha.5`.
