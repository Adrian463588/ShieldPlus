# Sprint 14 Tasks (`sprint-14-scan-firewall-ai-repair`)

- [x] **Phase 0 (RCA & OpenSpec)**: Reproduce and isolate all 3 root causes empirically; create OpenSpec delta and `Revision_16` audit docs.
- [x] **Phase 1 (`E16-F01` Scan & Versioned Pipe — TDD)**: Add failing unit/service tests for versioned pipe, idempotent duplicate focus, 4 concurrent scans, and worker drop guard; implement fix in `contracts`, `service`, `pipe_client`, `App.tsx`.
- [x] **Phase 2 (`E16-F02` Windows Firewall & UAC Elevation — TDD)**: Add failing tests for `"*"` app normalization, inbound/outbound ports, typed elevated CLI parsing, and live Windows rule reconciliation; implement fix in `shieldplus-windows`, `shieldplus-service`, `backend.rs`, `FirewallView.tsx`.
- [x] **Phase 3 (`E16-F03` AI Chatbot & Ollama — TDD)**: Add failing tests for `/api/tags` capability parsing, `"think": false` gating, HTTP 400 fallback, active model preference, and rich action result formatting; implement fix in `ollama.rs`, `assistant.rs`, `backend.rs`, `AssistantDock.tsx`, `App.tsx`.
- [x] **Phase 4a (`0.1.0-alpha.4` Local Build & `Revision_16`)**: Bump version to `0.1.0-alpha.4`, pass full Rust/Frontend/Live Windows/Ollama checks, build NSIS `.exe` + portable `.zip` + SBOM, and update `README.md`, `docs/RELEASE.md`, `docs/REQUIREMENTS_TRACEABILITY.md`, and `revisions/Revision_16/`.
- [ ] **Phase 4b (CI, PR Merge & GitHub Release `v0.1.0-alpha.4`)**: Push branch, pass GitHub Actions CI, merge PR to `main`, push annotated tag `v0.1.0-alpha.4`, and verify `release.yml` publishes setup `.exe` + portable `.zip`.
