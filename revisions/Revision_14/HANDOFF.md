# Revision 14 — Next-Phase Handoff

## Remaining Work Before Public Production GA
1. **GitHub Actions CI & Security Gate**:
   - Push `feat/shieldplus-sprint-08-12`, verify `rust` (`cargo audit`, `cargo deny check`, `fmt`, `clippy`, `test`), `service` (`scm_lifecycle`), and `desktop` (`tauri:foundation`) CI jobs pass cleanly before merge to `main`.
2. **Release Code Signing & Clean VM Matrix (`E03-F03`, `E09-F03`, `E14-F05`)**:
   - Sign `shieldplus-desktop.exe`, `shieldplus-service.exe`, and `ShieldPlus_*_x64-setup.exe` with EV Authenticode certificates.
   - Verify clean Windows 11 VM install/upgrade/rollback preserving pre-existing Ollama models, Microsoft Defender, and Windows Firewall rules.
3. **Prior Sprint 2–5 Hardware / Admin VM Gates**:
   - Run elevated tests for live Windows Firewall rules (`E05-F01`), `hosts` DNS sinkhole (`E05-F03`), physical USB unplug (`E04-F02`), multi-day scheduler DST/sleep soak (`E04-F03`), MV3 extension browser E2E (`E05-F04`), WHQL filesystem minifilter (`E06-F03`), and independent lab evaluation (`E09-F04`).
