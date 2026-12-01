# Revision 14 — Tool Inventory

Observed tool versions on Windows 11 Pro x64 (Build 26300, non-administrator host, NVIDIA GeForce RTX 2060 6 GB):

| Tool | Version / Status | Usage in Revision 14 |
|---|---|---|
| `rustc` / `cargo` | `1.100.0` | Workspace `fmt`, `clippy -- -D warnings`, `--locked --offline` tests & release binaries |
| Ollama Runtime | `0.40.19` (`127.0.0.1:11434`) | Local AI discovery, `gemma4:e2b` latency/VRAM & tool-calling verification |
| `nvidia-smi` | Present | Observed RTX 2060 VRAM (`1260 MiB` -> `4234 MiB / 6144 MiB`) during model execution |
| `node` / `npm` | `v24.11.0` / `11.6.1` | `tsc`, `eslint`, `vitest`, `vite build`, SPDX SBOM generation |
| `Python` + `Playwright` | `3.12.10` | Clean Crayon v2 browser checks (`320–1440px`, Light/Dark, focus restore) & named-pipe smoke |
| NSIS (`makensis`) | `3.13` (Tauri cache) | Built & silently tested `ShieldPlus_0.1.0-alpha.1_x64-setup.exe` (`9.43 MiB`) |
| `figcraft-cli.exe` | Installed locally | Generated & audited `design/clean-crayon-v2.figcraft` (`145` nodes, `100.0`) & overview PNG |
| `cargo-audit` / `cargo-deny` | Not installed locally | Executed in GitHub Actions CI `rust` job |
| `wix` / EV `signtool` | Not available locally | WiX MSI & EV Authenticode signing (`E14-F05`) remain `BLOCKED` |
| ClamAV DB on default path | CLI `1.5.3` installed; host `.cvd` absent locally | Live `clamav_runtime` ignored tests require `SHIELDPLUS_CLAMAV_DATABASE` CVD fixture |
