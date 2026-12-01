> **Download:** [ShieldPlus v0.1.0-alpha.1 source ZIP](https://github.com/Adrian463588/ShieldPlus/archive/refs/tags/v0.1.0-alpha.1.zip) · [Release notes](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.1)
>
> **Source preview only.** This release has no Windows installer or ready-to-run binary and is not production antivirus software.

# ShieldPlus

[![Foundation CI](https://github.com/Adrian463588/ShieldPlus/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Adrian463588/ShieldPlus/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Release](https://img.shields.io/badge/release-v0.1.0--alpha.1-orange.svg)](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.1)

ShieldPlus is an experimental, local-first Windows endpoint-security project built with Rust, Tauri v2, React, and TypeScript. Its goal is to grow into a lightweight desktop security companion while leaving Microsoft Defender and Windows security controls enabled.

## Project status

The current codebase is a development foundation, not a finished security product. Sprint 1 and Sprint 2 acceptance have **not** passed; Sprint 3–7 remain proposed and gated on prior sprint acceptance.

The repository contains a Tauri desktop shell, Rust contracts and a scanner library. A development-only Quick Scan path can call a locally configured ClamAV executable. The current tests include a deterministic YARA-X rule test, but YARA-X is not connected to the production scan pipeline. A partial, desktop-owned Quick Scan history list is present; native UI verification covers its empty state only. Runtime detection with a current, verified signature database has not been accepted.

These capabilities are **not implemented or not accepted**: Windows Security Service, continuous filesystem monitoring, USB auto-scan, scheduled scans, service-owned SQLite scan history, FreshClam updates, quarantine and restore, exclusions, Full Scan, Custom Scan, and background protection. Do not rely on ShieldPlus to protect a device or treat an unscanned file as safe.

## Download

The alpha release links to GitHub's source archive for tag `v0.1.0-alpha.1`. It contains source code only. There is no signed installer, executable download, bundled ClamAV engine, or verified updater. Review the [release notes](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.1) and [current acceptance status](revisions/Revision_09/ACCEPTANCE.md) before building.

## Build from source

### Requirements

- Windows 11 x64
- Rust toolchain in [`rust-toolchain.toml`](rust-toolchain.toml), with the MSVC target, Rustfmt, and Clippy
- Visual Studio Build Tools with the C++ workload and Windows SDK
- Node.js 24 and npm
- WebView2 Runtime
- ClamAV is optional for the development Quick Scan path; no engine or signature database is distributed here

### Commands

Run from the repository root unless noted:

```powershell
npm --prefix apps/desktop ci
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
npm --prefix apps/desktop run typecheck
npm --prefix apps/desktop run lint
npm --prefix apps/desktop run test
npm --prefix apps/desktop run build
npm --prefix apps/desktop run tauri:dev
```

For a local development scan, configure `SHIELDPLUS_CLAMAV_EXECUTABLE` and `SHIELDPLUS_CLAMAV_DATABASE` to point to a ClamAV executable and a signature database you manage. The application does not download, verify, or update signatures. A successful build does not verify malware-detection coverage.

The CI workflow also runs dependency audits and a Tauri compile check on Windows. A browser or compile check does not verify Windows Service, USB, filesystem-monitoring, installer, or endpoint-protection behavior.

## Design and security boundaries

- The frontend is unprivileged. Never add arbitrary shell execution or unrestricted filesystem access to IPC.
- Keep Microsoft Defender, UAC, Secure Boot, Memory Integrity, and Windows Firewall enabled.
- User-mode filesystem notifications are not guaranteed pre-execution blocking or kernel-level on-access protection.
- Do not use live malware on a personal or development machine. Detection fixtures belong in an isolated, authorized test environment.
- Report unsupported, unknown, and degraded behavior truthfully; never fabricate scan results or protection status.

See [Security policy](SECURITY.md), [threat model](docs/THREAT_MODEL.md), [architecture](docs/ARCHITECTURE.md), and [release constraints](docs/RELEASE.md).

## Project documents

- [Product requirements](docs/PRD.md)
- [Architecture](docs/ARCHITECTURE.md) and [IPC contract](docs/IPC_CONTRACT.md)
- [Data schema](docs/DATA_SCHEMA.md) and [design system](docs/DESIGN.md)
- [Test plan](docs/TEST_PLAN.md), [acceptance matrix](docs/ACCEPTANCE_MATRIX.md), and [requirements traceability](docs/REQUIREMENTS_TRACEABILITY.md)
- [Roadmap](docs/ROADMAP.md) and [agent instructions](AGENTS.md)
- [Sprint 3–7 planning pack](docs/sprints/README.md) and [cross-sprint traceability](docs/sprints/TRACEABILITY.md)
- [Latest implementation slice](revisions/Revision_09/OVERVIEW.md) and [acceptance evidence](revisions/Revision_09/ACCEPTANCE.md)
- [Latest Sprint 3 entry gate review](revisions/Revision_07/OVERVIEW.md)

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Contributions should map to an existing requirement or an approved OpenSpec change and include evidence for behavior they claim to implement.

## License

ShieldPlus source code is licensed under [GNU GPL v3.0 or later](LICENSE). Third-party tools, engines, signatures, rule sets, and assets retain their own licenses and redistribution terms. They are not bundled in this source preview; compatibility review is required before distributing any combined package.
