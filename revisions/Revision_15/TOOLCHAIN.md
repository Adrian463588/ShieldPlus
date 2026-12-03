# Revision 15 — Tool Inventory & Verification Environment

- **OS**: Windows 11 x64 (`x86_64-pc-windows-msvc`)
- **Rust Toolchain**: `rustc` / `cargo` `1.100.0` (Workspace lockfile enforced `--locked`)
- **Frontend**: Node.js `24.11.0`, npm, TypeScript `6.0.3`, Vite `8.4.0`, Vitest `5.1.2`, ESLint `10.16.0`
- **Desktop Packaging**: Tauri CLI `2.13.0` (`NSIS` setup `.exe` + portable `.zip` + SPDX SBOM)
- **Browser QA**: Playwright `1.65.2` (Playwright MCP against `vite preview` at `1024x640`, `1366x768`, `1920x1080`, Light/Dark)
- **Local Antivirus Tools Detected on Host**: `C:\Program Files\ClamAV\{clamscan.exe, freshclam.exe}` + `D:\Antivirus\freshclam.conf` (`DatabaseDirectory "D:\Antivirus\database"`)
- **Spec-Driven Tooling**: Spec Kit (`specify.exe` `1.65.2`), OpenSpec (`openspec/changes/sprint-13-functional-reliability-release`)
