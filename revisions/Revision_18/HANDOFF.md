# Revision 18 — Handoff (`v0.1.0-alpha.6`)

- **Release Target**: `v0.1.0-alpha.6` on branch `fix/sprint-16-quickscan-responsiveness` (to be merged via PR to `main` after all GitHub Actions checks pass, then tagged `v0.1.0-alpha.6`).
- **Build Outputs**:
  - NSIS Installer: `target/release/bundle/nsis/ShieldPlus_0.1.0-alpha.6_x64-setup.exe`
  - Portable Bundle: `target/release/bundle/portable/ShieldPlus_0.1.0-alpha.6_x64-portable.zip`
  - Checksums & SBOM: `revisions/Revision_18/evidence/SHA256SUMS.txt`, `revisions/Revision_18/evidence/sbom-spdx.json`
- **Next Operational Notes**:
  - Users running existing hosts with hundreds of thousands of stale `%TEMP%` files now benefit from ~5.4x faster path discovery, immediate `Running` progress, 30x fewer ClamAV DB reloads per batch, continuous DB-load heartbeats, instant `<5ms` cancellation, and persistent transactional Smart Cache across partial scans.
  - Production Authenticode EV code signing (`E14-F05`) remains `BLOCKED` pending a signing certificate.
