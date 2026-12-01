# Revision 14 — Reference Repository Gap Audit (`E12-F01`)

All 10 reference repositories from `docs/sprints/REPOSITORY_GAP.md` were audited read-only at pinned commits without copying non-compatible or unlicensed code. Every new Sprint 10/11 implementation in ShieldPlus is original `GPL-3.0-or-later` Rust/TypeScript code.

| # | Repository | Commit SHA | License (SPDX) | Disposition | Mapped Features & Disposition Rationale |
|---|---|---|---|---|---|
| 1 | `blade391off/Blade-Antivirus` | `51b457ca3c4afefd3dbbe58a384172047e18cb4a` | `NOASSERTION` | `Reuse` | Retained existing ShieldPlus scanner pipeline; benchmarked scan throughput in Sprint 12. |
| 2 | `vulnix0x4/a-better-antivirus` | `d0d5564d7212001fd12f8f99963ff7bb1d17a635` | `MIT` | `New` | Implemented alert-only synthetic canary decoys (`E12-F03`) with zero real credentials and no process freeze. |
| 3 | `HydraDragonAntivirus/HydraDragonAntivirus` | `21878820b27a2ff3663a9fadcdeabeb46a701cca` | `GPL-2.0` | `Defer` | Implemented bounded PE inspection (`E12-F04`) + correlation (`E12-F05`) originally; deferred Sigma/Suricata/ML/kernel (`E12-F06`). |
| 4 | `SIImole-ofc1/ST-SoftwareTool` | `137406862f809bfc54955c7dda830680459877bb` | `NONE` | `New` | Implemented original Win32/DXGI hardware telemetry (`E13-F04`) & hidden-file inspection (`E13-F02`); zero upstream code/EXE used. |
| 5 | `boxaccount/webroot-secureanywhere-antivirus` | `3b80c0f35ef79a0f3b8203b2a813559c64903fc4` | `NONE` | `Reject` | Static HTML marketing template only; rejected. |
| 6 | `Ahasun-h/SecurityGuard` | `12e83b2233d8b90bd4d995acab62f655ae246d00` | `MIT` | `New` | Implemented user-authorized SHA-256 + Authenticode Host Integrity Baselines in SQLite v3 (`E12-F02`). |
| 7 | `OCode3546/KillingTheRats` | `74e1d5d54cc766fa26346caf701e1db33ecba71c` | `GPL-2.0` | `Reuse` | Existing Tauri/ClamAV desktop workflow preserved; no Flutter rewrite. |
| 8 | `zain-hass/G-Data-Total-Security-Windows-Guide` | `73228ae9ec3f9f895feabe74ea4f9325417f4770` | `NONE` | `ReferenceOnly` | Documentation guide only. |
| 9 | `87owo/PYAS` | `d2aec13e0ed0461d831fbd8992adf6bdb821b5bc` | `NON-OSI` | `Reject` | Non-OSI license; zero upstream code reused. Original GPL-3.0 correlation (`E12-F05`) & static PE parser (`E12-F04`) authored cleanly. |
| 10 | `linx-systems/clamui` | `ba05cee46dfd4a309317441b88b894f20f89371a` | `MIT` | `Reuse` | Patterns already realized in existing ShieldPlus ClamAV + FreshClam suite (`E01`–`E03`). |
