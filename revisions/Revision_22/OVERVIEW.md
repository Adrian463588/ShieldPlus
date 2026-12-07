# Revision 22 — Production Hardening, Accessibility QA & Documentation

7 December 2026 · Branch `codex/shieldplus-final-hardening` from `main` @ `3354821` · Candidate version `0.1.0-alpha.8`.

Revision 22 closes the open P0/P1 reliability, security, and accessibility gaps identified in the post-Sprint 13 audit:
1. Enforces an exclusive Windows `FILE_SHARE_NONE` profile lock (`service.lock`) inside `shieldplus-service` before opening SQLite or quarantine storage so concurrent portable/local instances cannot corrupt a shared profile directory.
2. Hardens the Tauri AI assistant against indirect prompt injection by sanitizing untrusted telemetry strings (`sanitize_untrusted_text`) across scan signatures, correlated threat summaries, baseline IDs, GPU/storage names, and conversation turn history.
3. Adds a repeatable 96-state Edge/Playwright scaling (`100%`–`200%`) and accessibility verification script (`scripts/verify-ui-accessibility.mjs`).
4. Redesigns `README.md` with plain-language onboarding, links, build/verification instructions, and honest release boundaries while syncing `SECURITY.md`, `CHANGELOG.md`, `docs/RELEASE.md`, and traceability.

[Acceptance](ACCEPTANCE.md) · [Changes](CHANGELOG.md) · [Manual Windows Procedure](WINDOWS_MANUAL_ACCEPTANCE.md) · [Handoff](HANDOFF.md)
