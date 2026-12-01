# PRD Sprint 12 — UX, regression, security and release

Status: Proposed | 1 December 2026 | Owner: TBD (PO/BSA) | Epic E14 | Windows 11 x64

## Objective
Menghasilkan kandidat EXE yang nyata, konsisten, dapat diinstal dan tidak merusak proteksi existing.

## Requirements and acceptance
| ID | Priority | Requirement | Acceptance / observable outcome |
|---|---|---|---|
| E14-F01 | P0 | Clean Crayon UI | Original token system across screens and assistant; real states, no AI jargon, keyboard and DPI pass. |
| E14-F02 | P0 | Regression | All applicable G1–G9 and new S8–11 acceptance verified on actual Windows; G10 separate. |
| E14-F03 | P0 | Security review | Model injection, IPC auth, cloud privacy, installer tamper, dependency/license/rollback tested; no critical blocker. |
| E14-F04 | P0 | Performance | Benchmark with and without assistant, scan/cleanup contention, idle CPU/RAM, model latency; actual measurements against agreed budgets. |
| E14-F05 | P0 | Packaging | Signed NSIS EXE or approved MSI, install/upgrade/uninstall/rollback on clean VM; preserve Ollama models, Defender and foreign rules. |
| E14-F06 | P0 | Release evidence | Manifest of verified/unsupported/blocked capabilities, SBOM, changelog, known limits, approval; no public publish without sign-off. |

### UI/UX spec
Keep DESIGN.md tokens: warm canvas #F7F5EF, ink #202B35, accent #2359B0; dark #151B23; original restrained crayon illustrations only for empty states, no glassmorphism/gradient bloat. Segoe UI 14 body, 12 metadata, 20 sections; 4/8 spacing; compact sidebar. Assistant bottom-right 40–44px button, dock panel ~360–420px at desktop widths, overlay at narrow sizes with focus trap, Escape, restore focus. No obstruction of scan/cancel or system tray. Header Assistant, model selector/status, message stream, composer, concise suggestions; real job card with scope, status, progress, cancel; actual approval dialog separate from chat. Light/dark, 1024×640/1366×768/1920×1080, 100/150/200% DPI. WCAG 2.2 AA contrast, accessible names, keyboard, screen reader, high contrast and reduced motion; hover 120–180ms, transition 180–240ms, no artificial delay. Remove “AI-powered”, technical filler and fake metrics; error copy action-oriented. Screenshot review using Impeccable primary, Taste/Unslop only focused second pass.

### Verification / release
Run cargo fmt/clippy/test/audit/deny, frontend typecheck/lint/test/build and native Windows Tauri build with repo scripts; actual tauri-driver/Edge WebDriver smoke and manual native tray/UAC/installer tests. Playwright web preview cannot verify native IPC or service. Test clean install without Ollama, existing model preservation, cloud opt-out, fresh profile, offline, model/service crash, scan while AI running, rollback/migration, uninstall retaining user-owned Ollama. Use EICAR/AMTSO benign test, Defender attribution; no live malware. Benchmark fixed corpus with model tag/digest/context and hardware; baseline proposed idle CPU <1%, UI <=200 MiB, service <=100 MiB excl engines; model process budget separately measured, agree deviations. Verify Authenticode and Tauri updater signatures separately; SBOM/provenance; audit GPL and feed/model terms. Missing signing/independent assurance => relevant release BLOCKED; dev build only if appropriate. No test signing production, no disabling OS protections. Release manager and security owner approve complementary release; standalone only G10 independent evidence. Final handoff includes installer path/hash if actually built, exact commands/results, screenshots, RTM, blockers, rollback and release notes.

## Tools / skills
Tauri CLI/tauri-driver, Edge WebDriver, Playwright MCP, axe, Windows SDK/Procmon, cargo audit/deny/nextest, SBOM tooling, GitHub Actions, Figma MCP optional; Impeccable, Unslop, Taste, UI UX Pro Max, Emil, Superpowers.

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
