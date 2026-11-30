# Toolchain inventory

Observed on the Windows workspace on 2026-12-01:

| Tool | Version / status |
|---|---|
| Windows | Windows workspace; `cargo check` completed successfully |
| Rust compiler | `rustc 1.100.0 (0ef1bc386 2026-11-09)` |
| Cargo | `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| Node.js | `v24.11.0` |
| npm | `11.6.1` |
| Git | `2.47.1.windows.2` |
| GitHub CLI | `2.97.0` |
| Gitleaks | Not installed in PATH |
| cargo-audit | Not installed in PATH |
| cargo-deny | Not installed in PATH |

The GitHub Actions workflow installs and runs Rust and npm audits on `windows-latest`. Do not treat the local tool availability check as evidence that those audits passed; use the actual PR workflow result.
