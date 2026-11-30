# Sprint 0 implementation plan

## Decisions

1. Keep `docs/PRD.md` as the product requirement authority and preserve existing feature IDs.
2. Move runtime onboarding/dashboard/tray acceptance out of Sprint 0; reserve Sprint 0 for foundation artifacts and a non-privileged shell.
3. Use Tauri v2 + React/TypeScript/Vite; the frontend has no security authority.
4. Use the FigCraft 0.19.0 CLI because the MCP client is not connected. Do not claim Figma delivery.
5. Use OpenSpec-format files manually because the OpenSpec executable is absent. Do not claim CLI validation.
6. Do not add ClamAV, YARA-X, SQLite, WFP, WUA, or Windows service code to this scaffold.

## Work sequence

1. Resolve baseline conflicts and approve a Sprint 0 boundary.
2. Create feature acceptance, dependency, test, and evidence crosswalks.
3. Record official-reference research and technical feasibility limits.
4. Create the token source, low-fidelity frames, higher-fidelity MVP views, and a clickable prototype.
5. Create the minimal typed Rust contract and Tauri/React shell.
6. Add lockfiles, CI, security/dependency policy files, and evidence records.
7. Run only applicable local checks, inspect rendered frames and browser journeys, and record every result.

## Risks and rollback

The repository began without Git metadata. Initialize local Git only after preserving the original files and reviewing the complete diff. Do not push or publish. If a scaffold check fails, retain the error log and keep the shell marked `FAILED` or `BLOCKED`; do not weaken security settings to pass.
