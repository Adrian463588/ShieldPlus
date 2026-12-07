# Revision 22 — Acceptance Record (`0.1.0-alpha.8` Hardening)

7 December 2026 · Branch `codex/shieldplus-final-hardening` · Candidate `0.1.0-alpha.8` · Public Release `v0.1.0-alpha.7`.

| Area / ID | Status | Evidence |
|---|---|---|
| Exclusive service profile lock (`service.lock`, `S13R-F02`) | VERIFIED | `service_profile_lock_blocks_concurrent_service_on_shared_data_dir_and_releases_on_shutdown` passed in `cargo test --workspace --locked`. Second service sharing `data_dir` fails immediately without touching SQLite; succeeds after first shuts down. |
| Indirect prompt-injection sanitization (`S13R-F11`) | VERIFIED | `indirect_prompt_injection_in_incident_evidence_is_sanitized` passed in `shieldplus-desktop` unit tests. Control chars, bidi overrides (`\u{202E}`), and override strings in findings/summaries are stripped while citing valid job/correlation IDs. |
| Full Rust workspace gates | VERIFIED | `cargo fmt --all -- --check` (exit `0`), `cargo clippy --workspace --all-targets --locked -- -D warnings` (exit `0`), `cargo test --workspace --locked` (`76` passed, `0` failed, `5` ignored hardware/runner-only checks). |
| Frontend checks & production audit | VERIFIED | `tsc --noEmit` (exit `0`), `eslint src vite.config.ts` (exit `0`), `vitest run` (`10` passed), `vite build` (exit `0`), `npm --prefix apps/desktop audit --omit=dev` (`0` vulnerabilities). |
| Edge scaling & accessibility (`S13R-F09`) | VERIFIED | `node scripts/verify-ui-accessibility.mjs` exited `0`: `96` route states (`8` routes × `6` viewport/scale profiles `1.0`–`2.0` / `320px`–`1440px` × `2` themes), `reduced-motion`, `Tab + Enter` keyboard nav, accessible names on all visible controls, `0` horizontal overflow, `0` console/page errors. |
| Native OS DPI, Narrator/NVDA & interactive NSIS wizard (`S13R-F09`) | NOT RUN — HUMAN VALIDATION REQUIRED | Requires interactive Windows desktop scaling session, live screen reader, and GUI setup test; see [WINDOWS_MANUAL_ACCEPTANCE.md](WINDOWS_MANUAL_ACCEPTANCE.md). |
| EV Authenticode signing & tag publication (`S13R-F10`, `E14-F05`) | BLOCKED | Audited `Cert:\CurrentUser\My` (`0` certs), `Cert:\LocalMachine\My` (`0` certs), and GitHub Actions secrets (`0` secrets). `.github/workflows/release.yml` intentionally blocks unsigned tag publication. |
