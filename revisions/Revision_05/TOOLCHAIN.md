# Toolchain and Integration Inventory

Observed on 2026-12-01 in the Windows 11 Pro development environment:

- Rust and Cargo 1.100.0; Node 24.11.1; npm 11.6.1; Tauri CLI 2.13.0 in the frontend dependency tree.
- Spec Kit CLI specify 1.4.2 is available. The existing constitution is .specify/memory/constitution.md and the Sprint 0 artifacts are in specs/001-sprint-0-foundation. specs/README.md points to docs/PRD.md as the single product baseline; Revision_05 preserves that separation. A fresh specify check returned exit 0 and reported the CLI ready; this checks tool readiness, not requirement or implementation acceptance.
- OpenSpec CLI is unavailable. The repository has openspec/changes for Sprint 0 and Sprint 1; this revision adds a Sprint 2 proposal and delta specs there. CLI validation is NOT RUN.
- FigCraft CLI 0.19.0 is available from the prior tool inventory; its shared workspace instructions still refer to 0.18.1. Connected FigCraft MCP, Figma MCP, and Craft Anything were not available. No UI changes were made.
- Context7, Playwright, and GitHub MCP methods are exposed. Authentication/repository connection was not tested. No user data or samples were sent.
- cargo-audit, cargo-deny, cargo-nextest, cargo-llvm-cov, tauri-driver, and msedgedriver are unavailable.
- RTK 0.37.2, ClamAV binaries, and FreshClam are installed. Explicit scanner environment paths were absent; current signature freshness was not re-probed. Revision_04 records a stale local signature database.
- Exact underscore_party and Rust/Tauri-specific skills were not found in the installed skill set. General TDD, systematic debugging, verification, codebase design, and security review skills are available.
- No .git directory exists, so history inspection, isolated worktrees, and focused commits are unavailable in this checkout.

Tool absence is not treated as a successful check. No tools were installed by this revision.
