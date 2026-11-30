# Sprint 0 toolchain inventory

Environment checked 2026-11-30 on Windows 11 x64. A tool listed as installed is not necessarily selected as a runtime dependency.

| Tool | Observed version/capability | Status / use |
|---|---|---|
| Rust / Cargo | 1.100.0 stable MSVC; project pinned in `rust-toolchain.toml` | VERIFIED |
| rustfmt / Clippy | Rust components available | Configured; run results in Acceptance |
| Node / npm | 24.11.0 / 11.6.1 | Compatible with Vite/ESLint versions |
| Tauri CLI | 2.13.0 via npm; host also reports Tauri/MSVC/WebView2 | VERIFIED |
| React / React DOM | 19.3.1 | Pinned in package manifest and lock |
| Vite / React plugin | 8.4.0 / 6.3.0 | Pinned; strict loopback dev host |
| TypeScript | 6.0.3 | Pinned to satisfy verified `typescript-eslint` peer range (<6.1.0) |
| ESLint / typescript-eslint | 10.16.0 / 8.74.0 | Flat config; React hooks rules enabled |
| Vitest | 5.1.2 | Unit checks; no DOM mock added |
| FigCraft CLI | 0.19.0 local | Native `.figcraft`, export and design audit used; MCP not exposed |
| Spec Kit CLI | 1.4.2 | `specify check` passed; `init --here` refused non-empty directory without force; artifacts authored manually to preserve docs |
| OpenSpec CLI | Not on PATH | Change files authored in documented layout; CLI validation BLOCKED |
| Playwright MCP | Connector availability changed during session; web verification result recorded separately | If unavailable, use installed browser tool; do not claim native Tauri driver |
| GitHub MCP | Connector availability changed; no repo remote/auth configured | No remote write/push |
| Context7 | Available; official Tauri, React, and Vite docs queried | Docs only; no private code sent |
| Figma MCP / FigCraft MCP | Not exposed | Local FigCraft CLI fallback |
| Craft Anything / ArtCraft CLI | Not installed/exposed | No capability claims; original SVG authored locally |
| `tauri-driver` / Edge WebDriver | Not installed | Native WebDriver acceptance BLOCKED; browser test does not replace it |
| `cargo-nextest` | 0.9.152 available from crates.io; not installed locally | `.config/nextest.toml` configured; default `cargo test` used |
| `cargo-audit` | 0.23.0 verified from crates.io; not installed locally | CI pins installer version; local audit pending unless installed before handoff |
| `cargo-deny` | 0.22.2 verified, Rust 1.95 minimum | `deny.toml` and CI configured; local audit pending unless installed before handoff |
| `cargo-llvm-cov` | 0.9.2 verified; not installed | Coverage tool install/run NOT RUN; no coverage claim |

## Dependency policy

Direct npm dependencies are exact-pinned and `package-lock.json` is committed. Rust crates are resolved into `Cargo.lock`; Tauri and tauri-build have exact direct pins. All npm packages use reviewed public registry metadata and audit currently reports zero vulnerabilities. Rust license/advisory check remains dependent on configured `cargo-deny`/`cargo-audit` execution.

GitHub workflow actions are full-SHA pinned: checkout v7.0.1, setup-node v7.1.0, and the verified `dtolnay/rust-toolchain` repository revision. CI uses a read-only contents permission and Windows runners. It has not been run on GitHub from this local checkout.

## Known integration limits

The Spec Kit initialization command would require `--force` to merge a generated tree into the existing non-empty planning repo; that destructive merge was not used. OpenSpec CLI and MCP integrations are absent, so manually authored artifacts are not claimed CLI-validated. No repository remote or GitHub account was configured.

