# Revision 19 — README Overhaul, Menu Screenshot Gallery, Simplified CI & `v0.1.0-alpha.7` Release

- **Branch**: `docs/readme-ci-alpha7`
- **Base**: `main` @ `c81c146` (`v0.1.0-alpha.6`)
- **Feature ID**: `E19-F01`
- **Scope**:
  - Reorganized `README.md` with pastel gradient hero banner (`docs/screenshots/banner.jpg`), immediate top-of-page download links (NSIS `.exe` + portable `.zip`), 3-step quick start, plain-language FAQ, optional ClamAV/Ollama guide, and full 9-screen dark-mode gallery (`docs/screenshots/01-dashboard.png` .. `09-settings-assistant.png`) captured against live `shieldplus-service.exe --local-session`.
  - Simplified `.github/workflows/ci.yml` with Ponytail minimalism (consolidated duplicate `service` & `product-installer` rebuild jobs into required `rust` + `desktop` jobs while preserving `fmt`, `clippy`, workspace tests, `scm_lifecycle`, `cargo-audit`, `cargo-deny`, `npm audit`, `typecheck`, `lint`, `vitest`, and NSIS foundation install/uninstall smoke check).
  - Bumped release version to `0.1.0-alpha.7`.
