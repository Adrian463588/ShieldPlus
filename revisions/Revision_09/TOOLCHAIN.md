# Toolchain and integrations

| Tool | Observed status | Use / limit |
|---|---|---|
| Rust / Cargo | Available | Workspace tests, formatting, Clippy, and release Tauri build. Exact compiler versions were not captured in this revision. |
| Node / npm | Available | Desktop typecheck, lint, Vitest, Vite build, Tauri CLI. Exact versions were not captured. |
| FigCraft CLI | Verified, `figcraft-cli 0.19.0` | Rendered editable SVG wireframe to PNG. |
| FigCraft MCP | Not connected in the active tool inventory | Local CLI used as the verified fallback; no MCP design session was claimed. |
| Playwright MCP | Available but not used for this native slice | Native Tauri smoke was performed with CUA on Windows. |
| GitHub MCP | Not needed for local implementation | Delivery will use the repository's authorized GitHub CLI workflow. |
| cargo-audit / cargo-deny | Not run in this slice | No dependency changes; broader security review remains open. |

The FigCraft workspace contract was read. Ponytail guidance was read and applied; tests were written first. No external service received user files, scan reports, or local paths.
