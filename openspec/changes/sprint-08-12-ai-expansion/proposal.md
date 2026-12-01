# Sprint 08–12 — Local Ollama AI Action Assistant, Advanced Antivirus Expansion, Advanced Windows Maintenance, and Final Clean Crayon Release

Status: Active OpenSpec change delta extending merged Sprint 0–7 baseline (`main` @ `d3c81b8`). Canonical product requirements for `E10-F01` through `E14-F06` reside in `docs/sprints/Sprint_08/PRD_SPRINT_08.md` through `docs/sprints/Sprint_12/PRD_SPRINT_12.md` and `docs/sprints/TRACEABILITY_SPRINT_08_12.md`.

## Why

Sprint 0–7 established the service-owned ClamAV/YARA-X core scanner, named-pipe SID-authenticated IPC, SQLite sole-writer persistence, firewall/privacy modules, safe cleanup, startup/updates, and Clean Crayon foundation UI. Users now need:
1. A local-first natural-language Action Assistant bound directly to existing Windows Ollama (`http://127.0.0.1:11434`) without duplicate servers, mandatory login, or model downloads unless consented.
2. Genuine security capabilities audited from 10 reference repositories: user-authorized Host Integrity Baselines (`E12-F02`), alert-only synthetic Canary decoys (`E12-F03`), bounded static PE + Authenticode trust inspection (`E12-F04`), and deduplicated detection correlation (`E12-F05`) — explicitly deferring Sigma/Suricata/ML/kernel drivers (`E12-F06`).
3. Extended reversible Windows maintenance (`E13-F01`–`E13-F06`): Recycle Bin and opt-in Chrome/Edge `Cache_Data` preview/cleanup (never credentials/cookies/sessions), hardware telemetry via Win32 + DXGI, publisher-enriched software inventory, startup toggle parity, and hidden-file awareness in Storage Analyzer.
4. Real RTX 2060 Ollama latency benchmarks, native Windows testing, Clean Crayon v2 FigCraft wireframes, SBOM/checksum refresh, and NSIS setup `.exe` validation (`E14-F01`–`E14-F06`).

## Guardrails

- Unprivileged Tauri desktop owns loopback HTTP (`127.0.0.1:11434`, `no_proxy`, `redirect::Policy::none()`) to Ollama; privileged `shieldplus-service` never invokes AI models or connects outward for AI.
- Model responses NEVER bypass Rust confirmation, policy firewall, path canonicalization, or SID authorization. Cloud mode is opt-in, chat/advice only, and blocked from triggering local OS mutations.
- Zero copy of code from non-OSI/unlicensed reference repos (`87owo/PYAS`, `SIImole-ofc1/ST-SoftwareTool`, etc.); all new Rust/TypeScript code is original ShieldPlus (`GPL-3.0-or-later`).
- Preserve all Sprint 0–7 features, 8 primary navigation items, Defender/UAC/SecureBoot/HVCI intact, and SQLite v1/v2 data across v3 migration.
- Unsupported thermal sensors and unverified gates report `Unknown` / `BLOCKED` truthfully without fabrication.
