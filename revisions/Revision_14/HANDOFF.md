# Handoff

Inspect Revision 14 acceptance statuses before integrating changes or making release claims. Approval for unsigned development testing remains distinct from signing, upgrade, rollback, uninstall, independent security review and production publication.

See the [local package manifest](evidence/installer.md) for the build checksums.

- Build source with `npm --prefix apps/desktop ci`, `npm --prefix apps/desktop run build` and `cargo test --workspace --locked` on Windows.
- The native smoke script `scripts/test-native-assistant.mjs` accepts a desktop EXE and an installed local Ollama tag. Set `SHIELDPLUS_PLAYWRIGHT_CORE` to an existing Playwright Core installation. It writes disposable file and WebView2 fixtures plus local screenshots.
- Run product install, upgrade, rollback and removal on an isolated Windows fixture with Defender, Secure Boot and Memory Integrity enabled. Use the existing package flow. The S7 packaging script writes into Revision 13, so use the separate build commands when saving Revision 14 evidence.
- The added features have no schema migration or service policy update. Roll back to the Sprint 7 build using its approved deployment path. The assistant holds chats in memory and does not modify Ollama models.
