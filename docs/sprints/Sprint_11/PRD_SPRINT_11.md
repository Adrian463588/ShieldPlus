# PRD Sprint 11 — Advanced Windows maintenance

Status: Proposed | 1 December 2026 | Owner: TBD (PO/BSA) | Epic E13 | Windows 11 x64

## Objective
Memperluas maintenance ala CCleaner secara aman, transparan, dan reversible bila memungkinkan.

## Requirements and acceptance
| ID | Priority | Requirement | Acceptance / observable outcome |
|---|---|---|---|
| E13-F01 | P0 | Cleanup coverage | Preview user temp, approved app caches, recycle bin optional; categories explicit, no browser passwords/session data; actual sizes and skipped counts. |
| E13-F02 | P1 | Storage analyzer | Largest folders/files and category totals within selected scope; cancellable; access denied and reparse reported. |
| E13-F03 | P1 | Startup review | Existing startup inventory, impact only when measurable; reversible disable for supported noncritical items, preview and consent. |
| E13-F04 | P1 | Hardware monitor | Actual CPU/RAM/disk/GPU when APIs support; unsupported sensors Unknown; sample bounded. |
| E13-F05 | P1 | Installed software health | Read-only installed app/publisher/version inventory; approved update availability; no arbitrary package install/uninstall. |
| E13-F06 | P0 | Safety & chat parity | Chat calls same approved preview/execute APIs; protected/locked/changed targets refused; no duplicate job or forced reboot. |

### Business rules
Extend E08 only after gap audit. No registry cleaner, RAM booster, SSD defrag/secure erase claim, driver booster or deletion of Windows/component store, restore points, prefetch, Downloads/user docs, security caches by default. No auto shutdown/reboot. Use Windows-supported APIs and current identity checks. Cleanup preview returns categories, bytes, skip reasons, exact scoped targets, expiry and correlation id; mutation validates identity again. Recycle bin permanent empty requires separate explicit confirmation; do not promise rollback for permanent deletion. Browser caches opt-in only if supported and browser closed; no cookies/passwords/session history default. Duplicate files report-only in this sprint. Startup exclude OS/security-critical entries; reversible action audit. Windows Update/driver use existing WUA signed applicable package path; installed apps update only if existing approved trusted channel supports verification, otherwise guide user. Never run remote scripts. Hardware counters from supported OS interfaces; don't invent temperatures or battery health. Assistant offers cleanup/storage health/update cards but cannot directly delete arbitrary files or modify settings.

### Acceptance
VM with disposable user temp/cache fixture, locked/protected file, junction and identity changed after preview; before/after actual bytes, partial failure, expired preview, cancel, restart; non-admin denied where necessary. Startup rollback restores exact fixture state. Inventory handles missing publisher/version, WUA unavailable/reboot pending. Test on SSD and HDD when available; no guaranteed secure erase. Compare UI and chatbot same operation/result. Monitor load during scan + chat + storage analysis; queue bounded and protection prioritized.

## Tools / skills
Windows API/PDH/WUA/SetupAPI existing adapters, sysinfo only if compatible and justified, rusqlite, existing IPC; Ponytail, Karpathy, UI UX Pro Max; Procmon/ETW in lab.

## Delivery plan
1. Inventory and dependency readiness, gap/risks, approve spec delta.
2. Implement smallest end-to-end slice behind existing capability checks; tests first for deterministic policy.
3. Complete remaining approved requirements, negative and regression tests, UX review.
4. Native Windows evidence, security review, rollback and handoff.

## Owners / dependencies
PO/BSA accepts scope; service/Windows engineer owns IPC and native operations; UI engineer owns interaction; QA/security independently verifies. Entry depends on applicable earlier verified requirements, not simply sprint number.

## Governance, definition of ready/done (berlaku setiap sprint)
- Baca AGENTS.md, PRD.md, ARCHITECTURE.md, IPC_CONTRACT.md, DATA_SCHEMA.md, DESIGN.md, SECURITY.md, THREAT_MODEL.md, TEST_PLAN.md, REQUIREMENTS_TRACEABILITY.md, AGENT_TOOLCHAIN.md dan evidence sprint sebelumnya. Audit source/build aktual; dokumen bukan bukti implementasi. Baseline commit dan pemilik dicatat; estimasi setelah discovery.
- Spec Kit untuk baseline/constitution; OpenSpec untuk proposal, design, spec delta, tasks dan validasi; Superpowers untuk plan, worktree, TDD, debugging, review dan verification. Jangan membuat tiga spesifikasi yang saling bertentangan. Ikuti REVISION_WORKFLOW; gunakan Revision_NN berikutnya yang tersedia.
- Pertahankan Rust/Tauri v2/React TS, service Windows berotorisasi, SQLite service sole writer, worker terbatas, ClamAV/YARA-X. KISS/YAGNI, DRY, SOLID, clean code; tidak menambah framework tanpa ADR. Tidak ada shell/SQL generik, tidak menonaktifkan Defender, tidak mengirim sampel/rahasia/path ke cloud. Tidak ada dummy production, tombol palsu atau hasil simulasi yang disebut aktual.
- Entry: kontrak dan dependency terkait stabil; bila belum, perbaiki atau tandai BLOCKED dan lanjut hanya slice independen. Exit: seluruh P0 yang applicable punya bukti Windows aktual, review independen, regresi, dokumentasi, rollback, dan sign-off PO/security. Semua status awal NOT RUN. Tidak ada auto publish/push; commit lokal setelah review. Tidak ada klaim standalone tanpa G10.
- Evidence: requirement -> task -> code -> test -> evidence -> status; catat commit, OS/build, hardware, model tag/digest, versi tools, waktu, exit code, expected/actual, log tersanitasi dan screenshot bila relevan. Status VERIFIED hanya untuk bukti nyata; FAILED/BLOCKED/NOT RUN tetap eksplisit. Fixture benign/EICAR di VM berizin, jangan unduh malware. Linux CI bukan bukti Windows.
- Toolchain: gunakan registry TOOLCHAIN_RESEARCH.md dan existing AGENT_TOOLCHAIN; pin commit/version dan license; inspect SKILL.md, permissions, smoke test. Jangan jalankan installer/script upstream tak ditinjau. Skills/MCP development-only, bukan runtime dependency.

## Checklist
- [ ] Actual inventory and spec delta approved
- [ ] Applicable P0 and agreed P1 implemented or explicitly blocked
- [ ] Native Windows positive/negative evidence and regression
- [ ] Security/privacy, UX and performance gates
- [ ] RTM, revision, rollback and handoff updated
