# Toolchain inventory

| Tool | Observed state | Evidence / limit |
|---|---|---|
| Windows x64 / MSVC Rust | Available | Rust/Cargo 1.100.0 from `rust-toolchain.toml`; workspace MSRV 1.95 for YARA-X 1.25.0. Rust fmt, test, Clippy and Tauri build passed. |
| Node / npm / Tauri | Available | Node 24.11.0, npm 11.6.1, local Tauri CLI 2.13.0; actual frontend scripts are `typecheck`, `lint`, `test`, `build`, `tauri:dev`, and `tauri:build`. |
| ClamAV | Installed | `clamscan.exe` 1.5.3. Signature version 28096 built 2026-08-18; `sigtool --info` reports older than 7 days and signature verification OK. |
| FreshClam | Installed/configured | Local config points at `D:\Antivirus\database`; no update was run. |
| YARA-X | Rust crate pinned | 1.25.0, BSD-3-Clause, MSRV 1.95.0; default tests passed. The benign rule is test-only; source/provenance for production rules is open. |
| SQLite / rusqlite | Not added | Candidate 0.43.0 was inspected earlier; no DB dependency or migration is present. |
| OpenSpec CLI | Missing | Change proposal/spec maintained manually; CLI validation not run. |
| Spec Kit CLI | Present | Sprint 0 baseline reviewed; no competing specification was created. |
| `cargo-audit`, `cargo-deny`, `cargo-nextest`, `cargo-llvm-cov` | Not found in current PATH | Dependency, licensing, coverage, and extended test runs unavailable. |
| `tauri-driver`, Edge WebDriver | Not found in current PATH | Native UI automation unavailable; manual native UI observation was performed. |
| FigCraft / Figma / Craft Anything | FigCraft CLI 0.19.0 available; MCP unavailable | Used local design artifact fallback; Figma MCP, Craft Anything and ArtCraft CLI not found. |
| MCP integrations | Methods exposed | Context7, Playwright, and GitHub MCP are available in session; authentication/connectivity was not checked. No project files, user paths, samples, or logs were uploaded. |
| Skills | Selected installed skills applied | Ponytail, Caveman, TDD, systematic debugging, codebase-design, Andrej Karpathy, verification-before-completion, Impeccable 4.8.0, FigCraft design. Exact `underscore_party` and Rust/Tauri-specific skills not found. Newer Impeccable 4.12.0 notice is included in the final handoff. |
| Git repository | Missing | No `.git` metadata, history, branch or remote; focused commit cannot be created in this workspace. |

No external sample data, user paths, secrets, or logs were uploaded to MCP. No new development tool or engine was installed.
