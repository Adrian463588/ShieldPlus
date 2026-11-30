# ShieldPlus — Execution Prompt Sprint 07: Production Hardening, Assurance & Release

Act as Principal Architect, Product Manager, Business System Analyst, Senior Rust/Tauri and Windows Endpoint Security Engineer, UI/UX Engineer, QA Lead and DevSecOps Engineer. Execute the existing ShieldPlus repository, not a new project. Read AGENTS.md and [PRD Sprint 07](PRD_SPRINT_07.md) before any change. Follow canonical Revision 02 feature IDs and the latest accepted repository delta.

## Objective and stop condition
Menghasilkan kandidat rilis open-source yang auditable, stabil, signed dan jujur tentang cakupan proteksi. Preserve all working functionality and frontend. Entry gate: Semua P0 sprint sebelumnya diverifikasi; backlog residual risk disetujui; signing/independent review tersedia atau release dibatasi. Scope: Release engineering, end-to-end regression, supply-chain, installer/update recovery, independent assurance; tidak memaksakan standalone claim. Stop at Sprint 7 acceptance; do not proceed automatically to the next sprint or release.

## Execution order
1. Inspect git status, source tree, previous revisions, tool inventory and actual Windows test environment. Map every existing feature and UI control in scope to backend, IPC, persistence, and tests. Record baseline commit and blockers. Rerun Sprint 1–6 P0 regression (ClamAV/YARA-X, scan/updates/quarantine/history, service, USB, scheduler, frontend and other accepted capabilities). Repair blocking defects first; if missing dependencies, mark dependent requirements BLOCKED and continue independent work only.
2. Use Spec Kit baseline + OpenSpec delta + Superpowers planning/TDD. Write feature acceptance tests before code, threat model and ADRs for new privileged operations; assign owners, dependencies and estimates based on actual repo. Coordinate migrations/IPC with one integrator.
3. Implement the following slices one at a time: UI action/event → validated typed IPC → Rust service → native adapter → actual result → persistence/audit → UI snapshot/notification. Reuse existing scanner, policy, update and database modules. No redundant engine or speculative framework.

### Implement E09-F01 — Activity and notifications
- Backend: Audit activity dan notifications lintas fitur: correlation ID, severity, pagination, retention, actual source, deduplication; redacted export.
- Safety and negative paths: No promotional popup, no secrets/path exposure lintas user; notification failure tidak menghapus audit.
- Frontend: Activity/Notification center/tray; filter, export, actionable messages.
- Prove end-to-end: Trigger real events dari scan/USB/network/utility; pagination, crash/reconnect, retention, access control, notification duplicate.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E09-F02 — Settings and policy
- Backend: Audit settings dan policy end-to-end: schema version, defaults, validated changes, optimistic concurrency, safe reset dan migration.
- Safety and negative paths: Admin-only policy enforcement, backend source of truth, no silent protection disable; managed policy wins.
- Frontend: Settings; pending/applied/failed, revision conflict, documented defaults.
- Prove end-to-end: Concurrent edits, invalid input, migration, reset, service disconnected, unauthorized update, restart and persistence.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E09-F03 — Supply chain and release
- Backend: Pin dependency/CI, SBOM, license notices, signed EXE/MSI, updater artifacts, verified manifest, rollback, clean VM install/upgrade/uninstall, publish plan.
- Safety and negative paths: Authenticode, updater signature dan driver signing berbeda; private keys isolated; no unsigned public release pretending signed; no automatic publish without authorization.
- Frontend: Onboarding/Update/About; release notes, version, verification failure and recovery.
- Prove end-to-end: Fresh install, upgrade from prior supported version, interrupted upgrade, signature tamper, offline, uninstall preserves foreign firewall rules and OS security; verify artifact hashes, provenance, SBOM.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E09-F04 — Independent assurance
- Backend: Threat model refresh, independent security review, compatibility and detection evaluation; classify release complementary vs standalone based on evidence.
- Safety and negative paths: EICAR/AMTSO functional checks bukan detection-rate benchmark; no parity claim with commercial AV; standalone requires applicable driver/platform requirements and independent evidence.
- Frontend: Security overview/About; truthful capabilities, limitations, support links.
- Prove end-to-end: Native Windows supported builds, Defender coexistence, workload benchmark, benign corpus false positives, independent controlled malware evaluation only by qualified lab; missing gate BLOCKED.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

## Toolchain specific to this sprint
- Libraries: Existing Rust/Tauri stack only; cargo-audit, cargo-deny, cargo-nextest, cargo-llvm-cov, cargo-fuzz where justified; CycloneDX or SPDX SBOM tooling; tauri-plugin-updater; avoid new runtime deps for release.
- Tools: GitHub Actions Windows runners + isolated Windows VM; SignTool, Tauri signer/updater, MSIX/NSIS/MSI tooling sesuai baseline, Sysinternals, WPR/WPA, tauri-driver/Edge WebDriver, Playwright, dependency audit, SBOM/provenance verification; Driver Verifier/HLK only if driver included.
- Read the PRD references before selecting API or dependency; validate upstream version, license, Windows build, and actual installed skill. No mandatory external paid tool.

## Governance lintas sprint
- Baseline: AGENTS.md, docs/PRD.md, ARCHITECTURE.md, DESIGN.md, SECURITY.md, THREAT_MODEL.md, DATA_SCHEMA.md, IPC_CONTRACT.md, REQUIREMENTS_TRACEABILITY.md, AGENT_TOOLCHAIN.md, REVISION_WORKFLOW.md. Baca source code dan evidence sprint sebelumnya; jangan asumsikan telah lulus.
- Product owner (PO) menyetujui scope/prioritas; BSA mengelola requirement/RTM; architect dan security reviewer menyetujui kontrak dan risiko; Rust/Windows engineer memiliki backend; UI engineer mengintegrasikan UI; QA menguji; DevSecOps mengelola release. Peran dapat dipegang orang yang sama, tetapi review keamanan independen diperlukan untuk klaim rilis.
- Definition of Ready: requirement ID, actor, business rule, dependency, acceptance, risk, owner, test environment, dan scope disepakati. Estimasi effort setelah discovery; tidak ada tanggal atau velocity fiktif.
- Spec Kit untuk baseline/constitution; OpenSpec untuk delta, design, tasks, validation; Superpowers untuk planning, TDD, debugging, worktree, review. Satu sumber requirement; jangan duplikasi spec. Isolated worktree hanya untuk task independen; integrator menguasai schema, IPC, lockfiles.
- KISS, YAGNI, SOLID, DRY, Ponytail dan Karpathy Skills: perubahan kecil, reusable existing modules, tidak menghapus security controls demi simplifikasi. RTK/Caveman untuk ringkasan; raw logs dan exit codes tetap utuh. underscore_party hanya bila identitas terverifikasi.
- Skill kandidat: Rust Best Practices, Tauri backend, security audit, testing, Taste/Impeccable/Unslop (pilih satu primary), UI UX Pro Max. PM Skills untuk backlog/acceptance. Context7 untuk dokumentasi; Playwright MCP untuk web UI; GitHub MCP scoped; Figma MCP untuk design context. Craft Anything untuk referensi yang diizinkan, FigCraft/ArtCraft untuk wireframe/aset bila tersedia. Semua development-only; verifikasi upstream, versi, permission, license, smoke test, jangan kirim data pengguna atau vault ke MCP.
- Semua fitur local-first, no VPN, no paid runtime, no telemetry wajib. Defender, Windows Firewall, UAC, Secure Boot, HVCI tetap dipertahankan. Tidak ada arbitrary shell dari UI; least-privilege service dan authenticated named pipe, caller SID/authorization, request bounds, per-user scope, audit.
- Frontend existing tetap dipakai: typed Tauri Commands untuk request, Channels untuk progress, event untuk invalidation, reconnect snapshot + sequence; backend adalah source of truth. UI menyatakan actual pending/applied/failed, unknown/unsupported/degraded, coverage dan last updated. Jangan fake protection/progress. Crayon + soft clay, keyboard, focus, 100–200% DPI, 1024×640, light/dark, reduced motion, 120–240 ms bila berguna. Wireframe perubahan saja, export lokal jika Figma unavailable.
- NFR baseline: Windows 11 x64/16 GB; idle CPU <1% rata-rata 10 menit; UI private working set <=200 MiB; service <=100 MiB tanpa engines; combined engine target <=2 GiB; background scan CPU <=30% target normalized total; p95 status IPC <150 ms. Ukur seluruh process tree, cold/warm, loaded/idle, disk I/O, event loss dan p95; laporkan deviasi, jangan palsukan angka. Target bukan hasil pengujian.
- Test actual Windows di VM/host yang diotorisasi; fixture benign, EICAR jika sesuai, jangan gunakan live malware pada host personal. Defender interception dicatat sebagai batasan. Playwright web saja bukan native validation; tauri-driver + supported Edge WebDriver atau native harness. Test mock hanya untuk unit/isolated tests.
- Baseline commands kandidat (sesuaikan workspace dan scripts yang benar): `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked`, `cargo audit`, `cargo deny check`, `cargo nextest run`, `npm ci`, npm scripts lint/test/build yang benar-benar tersedia, `cargo tauri build` dari lokasi yang sesuai. Jangan mengarang output atau command project. Simpan tool versions, command, exit code, commit, OS/build, fixture, expected/actual, review dan evidence.
- Definition of Done: implementation + native evidence + relevant regression + security review + updated RTM + documented residual risk; VERIFIED/FAILED/BLOCKED/NOT RUN. Tidak boleh archive delta unaccepted. Focused local commits; merge/push/publish hanya sesuai otorisasi. Stop pada sprint acceptance gate.

## Deliverables
Create the next available `revisions/Revision_NN/` (not necessarily number 7). Save OVERVIEW.md, PLAN.md, TOOLCHAIN.md, REGRESSION_AUDIT.md, BACKEND_IMPLEMENTATION.md, FRONTEND_INTEGRATION.md, ARCHITECTURE_DELTA.md, IPC_SCHEMA_DELTA.md, SECURITY_REVIEW.md, PERFORMANCE_REPORT.md, TEST_RESULTS.md, REQUIREMENTS_TRACEABILITY.md, ACCEPTANCE.md, CHANGELOG.md, HANDOFF.md. Use evidence/screenshots, evidence/raw-logs, evidence/test-results, evidence/benchmarks and evidence/diagrams. Include native test environment and commit identifiers; don't create fake files for missing evidence. Canonical production code remains at root; revision snapshots are historical.

## Acceptance checklist
- [ ] Prior sprint P0 regression executed and blocking dependencies resolved or reported.
- [ ] E09-F01: Activity and notifications — native acceptance evidence recorded.
- [ ] E09-F02: Settings and policy — native acceptance evidence recorded.
- [ ] E09-F03: Supply chain and release — native acceptance evidence recorded.
- [ ] E09-F04: Independent assurance — native acceptance evidence recorded.
- [ ] Every in-scope frontend interaction connected to actual backend or explicitly unavailable.
- [ ] Authorization, failure, rollback, restart, offline and performance tests relevant to scope executed.
- [ ] Anti AI Slop, accessibility, architecture, security, dependency and independent review performed as appropriate.
- [ ] RTM, revision evidence, focused commit and handoff completed.
- [ ] Sprint gate: Release candidate passes mandatory gates; public publishing only after approval; standalone status remains BLOCKED unless separate assurance gate passes.

Final report: feature ID, requirement, expected/actual, test command and exit code, evidence path, status, blockers, residual risk, owner and next step. Never claim VERIFIED from build success alone. Do not self-approve missing security/signing gates. Do not automatically publish or push.
