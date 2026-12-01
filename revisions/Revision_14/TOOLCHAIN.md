# Toolchain

Rust 1.100.0, Cargo, Windows x64 MSVC, Node 24.11.0, npm, RTK, Git, GitHub CLI, FigCraft MCP headless and Ollama 0.40.19 were exercised. Spec Kit CLI and tauri-driver were located. A supported Playwright Core CDP client is available for native WebView2 smoke testing. The repository lockfiles pin dependency versions. Rust package auditing runs in the existing GitHub workflow.

FigCraft used the existing tokens and editable `design/local-assistant.figcraft` and `design/device-inspection.figcraft`. Exports are in `design/exports/`. The design review focused on hierarchy, light theme readability and fitted layouts. Native theme, DPI and keyboard scenarios have their own evidence requirements.

Context7 resolved the official Ollama repository and returned the nearest v0.40.15 API reference. Runtime checks used the installed v0.40.19.

Edge WebDriver, local cargo-audit and cargo-deny were unavailable in the initial PATH. FigCraft was reachable through its scoped stdio server. GitHub API work used the installed GitHub CLI. No optional MCP, package or account is needed at application runtime except Ollama for assistant responses.
