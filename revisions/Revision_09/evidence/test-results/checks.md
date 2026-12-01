# Revision 09 check summary

Commands and exit codes:

- `rtk cargo fmt --all -- --check` — 0
- `rtk cargo clippy --workspace --all-targets --locked -- -D warnings` — 0
- `rtk cargo test -p shieldplus-desktop scan_history::tests --locked` — 0; 8 passed
- `rtk cargo test --workspace --locked` — 0; 24 passed, 1 ignored
- `rtk npm --prefix apps/desktop run typecheck` — 0
- `rtk npm --prefix apps/desktop run lint` — 0
- `rtk npm --prefix apps/desktop test` — 0; 8 passed
- `rtk npm --prefix apps/desktop run build` — 0
- `rtk npm --prefix apps/desktop run tauri:build` — 0; no-bundle desktop executable built
- FigCraft CLI render — 0; 1280×800 design preview

This summary complements the per-test observations in `../../TEST_RESULTS.md`; it does not claim raw log capture for every command.
