# Revision 05 Regression Check Summary

Host: Windows 11 Pro build 26300. Date: 2026-12-01.

Commands were run through rtk proxy to retain unfiltered output. Every log contains the command and EXIT_CODE marker. Raw logs use the repository's feature/test/UTC timestamp naming convention; see evidence/raw-logs/INDEX.md.

- cargo fmt --all -- --check: 0
- cargo test --workspace --locked: 0; 15 passed, 1 ignored
- cargo clippy --workspace --all-targets --locked -- -D warnings: 0
- cargo build -p shieldplus-desktop --locked: 0
- cargo build -p shieldplus-desktop --release --locked: 0
- npm --prefix apps/desktop run typecheck: 0
- npm --prefix apps/desktop run lint: 0
- npm --prefix apps/desktop run test: 0; 6 passed
- npm --prefix apps/desktop run build: 0
- specify check: 0; Spec Kit CLI reports ready (tool readiness only)

These checks do not verify service or Sprint 2 functionality. The ignored ClamAV runtime test was not run because its explicit engine/database environment configuration was absent. Signature freshness was not re-probed.
