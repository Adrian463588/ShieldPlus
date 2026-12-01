# Revision 13 — Tool Inventory

Observed tool versions on local Windows 11 Pro x64 host (Build 26300, standard non-admin user) and CI status:

| Tool | Version / Status | Usage in Revision 13 |
|---|---|---|
| `rustc` | `1.100.0 (0ef1bc386 2026-11-09)` | Workspace & Tauri release compilation (`--locked`) |
| `cargo` | `1.100.0 (3acc79c0c 2026-11-05)` | `fmt`, `clippy --all-targets -- -D warnings`, workspace tests |
| `node` / `npm` | `v24.11.0` / `11.6.1` | TypeScript check, ESLint, Vitest, Vite production bundle |
| `Python` | `3.12.10` | Playwright Clean Crayon v2 verification & live Win32 pipe smoke |
| NSIS (`makensis`) | `3.13` (Tauri cache) | Builds `ShieldPlus_0.1.0-alpha.1_x64-setup.exe` & `ShieldPlus Foundation` |
| FigCraft CLI (`figcraft-cli.exe`) | Installed locally | Generated `design/clean-crayon-v2.figcraft` (129 nodes, audit score `100.0`) |
| ClamAV / FreshClam | `1.5.3` (`clamscan.exe` on host) | Live `clamav_runtime` ignored test execution with explicit DB env vars |
| `cargo-audit` / `cargo-deny` | Not installed locally | Executed in GitHub Actions `rust` job against `Cargo.lock` & `deny.toml` |
| `wix` (WiX Toolset) | Not installed locally | MSI packaging blocked locally (`NSIS` x64 verified) |
| Authenticode EV (`signtool.exe`) | Unavailable locally | Release binaries & installer unsigned (`BLOCKED`) |
| Elevated admin / Hardware / Lab | Non-admin host; no test USB flash | Live elevated Firewall/hosts write, USB unplug, kernel driver, AV lab `BLOCKED` |
