# Revision 22 Changes

- `crates/shieldplus-service/src/state.rs`: Added `acquire_profile_lock` using exclusive `FILE_SHARE_NONE` `service.lock` held for `ServiceContext` lifetime.
- `crates/shieldplus-service/tests/service_integration.rs`: Added `service_profile_lock_blocks_concurrent_service_on_shared_data_dir_and_releases_on_shutdown`.
- `apps/desktop/src-tauri/src/assistant.rs`: Added `sanitize_untrusted_text` and applied it to scan findings, threat correlations, baseline IDs, GPU/storage strings, and recent turn history.
- `apps/desktop/src-tauri/src/ai_tests.rs`: Added `indirect_prompt_injection_in_incident_evidence_is_sanitized`.
- `scripts/verify-ui-accessibility.mjs`: Added repeatable 96-state Edge accessibility and `100%`–`200%` scale-factor verification runner.
- `README.md`, `SECURITY.md`, `CHANGELOG.md`, `docs/RELEASE.md`, `docs/REQUIREMENTS_TRACEABILITY.md`, `openspec/changes/sprint-13-repository-enrichment/tasks.md`, and `revisions/Revision_22/`: Updated humanized documentation, signing prerequisites, manual OS acceptance steps, and traceability.
