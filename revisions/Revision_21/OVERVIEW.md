# Revision 21 — Safe Windows setup & Sprint 13 enrichment

6 December 2026. Baseline `74bcfeb` in [PR #20](https://github.com/Adrian463588/ShieldPlus/pull/20). Scope covers S13R-F02, S13R-F04..F11 and contributes to E09-F03. Initial scan and canary evidence remain in [Revision 20](../Revision_20/ACCEPTANCE.md).

The published alpha.7 sidecar is a detached process. When it stays active, the previous NSIS setup can start overwriting installed files before checking the sidecar executable. The candidate checks the executable before copying or removing files. It also checks the registered installation when opening the interactive wizard because Tauri can offer to uninstall the previous version before copying new files.

[Plan](PLAN.md) · [Changes](CHANGELOG.md) · [Toolchain](TOOLCHAIN.md) · [Acceptance](ACCEPTANCE.md) · [Release evidence](RELEASE_EVIDENCE.md) · [Handoff](HANDOFF.md)
