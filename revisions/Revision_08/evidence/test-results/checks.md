# Revision 08 check summary

Raw command result summary for this worktree:

- `rtk cargo fmt --all -- --check` — exit 0.
- `rtk cargo test -p shieldplus-desktop scan_history::tests --locked` — exit 0; 5 passed, including the regression test for concurrent first-open migration.
- `rtk cargo clippy --workspace --all-targets --locked -- -D warnings` — exit 0.
- `rtk cargo test --workspace --locked` — exit 0; 21 passed, 1 ignored.
- `rtk npm --prefix apps/desktop ci` — exit 0; 216 packages added; audit summary 0 vulnerabilities.
- Frontend typecheck, lint, tests, and build — each exit 0; 6 tests passed.
- `rtk npm --prefix apps/desktop run tauri:build` — exit 0; no-bundle release executable built.

The ClamAV runtime fixture prerequisites were absent. See [TEST_RESULTS.md](../../TEST_RESULTS.md) for limitations and gate status.
