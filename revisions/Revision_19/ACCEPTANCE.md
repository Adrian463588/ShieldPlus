# Revision 19 — Acceptance Matrix (`v0.1.0-alpha.7`)

| ID | Requirement | Verification Evidence | Status |
|---|---|---|---|
| `E19-F01` | Pastel banner (`docs/screenshots/banner.jpg`), easy-to-read download-first `README.md` with 9-screen dark gallery, simplified Ponytail `.github/workflows/ci.yml`, `v0.1.0-alpha.7` build & release | Generated pastel banner visually verified (`ShieldPlus` / `Local-First Windows Security Suite`), Playwright connected dark-mode screenshots (`01`..`09` visually verified clean), `ci.yml` simplified from 152 -> 69 lines keeping `rust` & `desktop` gates green, `build-release.ps1` + `cargo test` (`65/65`) + `npm test` (`9/9`) green | **VERIFIED** |
| `E14-F05` | Production EV Authenticode code signing | No EV certificate / HSM configured | **BLOCKED** |
