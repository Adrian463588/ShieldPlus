# ShieldPlus — Execution Prompt Sprint 06: System Optimizer, Shredder, Windows & Driver Update

Act as Principal Architect, Product Manager, Business System Analyst, Senior Rust/Tauri and Windows Endpoint Security Engineer, UI/UX Engineer, QA Lead and DevSecOps Engineer. Execute the existing ShieldPlus repository, not a new project. Read AGENTS.md and [PRD Sprint 06](PRD_SPRINT_06.md) before any change. Follow canonical Revision 02 feature IDs and the latest accepted repository delta.

## Objective and stop condition
Memelihara sistem dengan tindakan yang dapat dipahami, aman, dan terukur. Preserve all working functionality and frontend. Entry gate: Service authorization, action journal, update verification dan UI confirmation pattern stabil. Scope: Cleanup allowlist, storage/startup, file shredder terbatas, WUA; tidak ada registry cleaner, RAM booster, BIOS flashing atau driver mirror. Stop at Sprint 6 acceptance; do not proceed automatically to the next sprint or release.

## Execution order
1. Inspect git status, source tree, previous revisions, tool inventory and actual Windows test environment. Map every existing feature and UI control in scope to backend, IPC, persistence, and tests. Record baseline commit and blockers. Rerun Sprint 1–5 P0 regression (ClamAV/YARA-X, scan/updates/quarantine/history, service, USB, scheduler, frontend and other accepted capabilities). Repair blocking defects first; if missing dependencies, mark dependent requirements BLOCKED and continue independent work only.
2. Use Spec Kit baseline + OpenSpec delta + Superpowers planning/TDD. Write feature acceptance tests before code, threat model and ADRs for new privileged operations; assign owners, dependencies and estimates based on actual repo. Coordinate migrations/IPC with one integrator.
3. Implement the following slices one at a time: UI action/event → validated typed IPC → Rust service → native adapter → actual result → persistence/audit → UI snapshot/notification. Reuse existing scanner, policy, update and database modules. No redundant engine or speculative framework.

### Implement E08-F01 — Optimizer
- Backend: Scan allowlisted temporary files, preview path/size/reason; pilih item, revalidate identity dan consent sebelum delete; catat actual freed bytes.
- Safety and negative paths: Protected paths, reparse points, locked files dan changed identity ditolak/skip; tidak bersihkan quarantine, browser credentials, Windows component store atau user documents otomatis.
- Frontend: Utilities > Optimizer; review list, selected size, confirmation, actual summary.
- Prove end-to-end: Uji fixture temp, junction menuju protected path, file berubah setelah preview, access denied, partial failure; actual bytes tidak disamakan dengan estimate.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E08-F02 — Storage and startup
- Backend: Storage analysis read-only dengan traversal bounded; inventory startup via supported interfaces; enable/disable hanya pada scope yang dapat dipulihkan.
- Safety and negative paths: Jangan ubah boot/system services atau security startup; ukuran logical vs allocated dijelaskan; undo jika supported.
- Frontend: Utilities > Storage/Startup; breakdown, source, impact, undo.
- Prove end-to-end: Fixture nested dirs, sparse/hardlink, access denied; reversible startup fixture dan restart; unauthorized change ditolak.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E08-F03 — File shredder
- Backend: Best-effort shred file milik pengguna pada HDD yang teridentifikasi, preview irreversible, explicit confirmation, revalidate identity dan protected path deny.
- Safety and negative paths: SSD/TRIM/wear leveling, snapshots, COW, backup dan hardlinks membuat jaminan erasure tidak valid; SSD/unknown media tampilkan keterbatasan dan opsi delete biasa, tanpa klaim sanitization.
- Frontend: Utilities > Shredder; media type, warnings, irreversible consent, outcome.
- Prove end-to-end: Disposable HDD/virtual test fixture untuk logical behavior (bukan bukti physical erase); test junction, hardlinks, locked file, cancellation/partial overwrite, SSD/unknown refusal policy.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E08-F04 — Windows Update
- Backend: WUA COM discovery, applicable updates, metadata, download/install dengan explicit consent dan policy respect; tampilkan reboot pending dan hasil per update.
- Safety and negative paths: Jangan bypass WSUS/GPO, force restart, disable Windows Update orchestrator atau menjanjikan rollback semua update; defer saat konflik active servicing.
- Frontend: Utilities > Windows Update; source, KB, size, selection, stage, reboot prompt.
- Prove end-to-end: Authorized VM: actual WUA query, applicable update install jika tersedia, offline, no updates, policy denied, per-item failure, reboot pending; jika tidak ada update install NOT RUN.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E08-F05 — Driver inventory and update
- Backend: SetupAPI/Configuration Manager inventory, device instance, current provider/version; WUA applicable driver offers; install hanya signed applicable packages setelah consent.
- Safety and negative paths: Tidak gunakan third-party driver sites, force downgrade/BIOS/firmware, atau menganggap versi terbaru selalu cocok; rollback hanya jika Windows mendukung.
- Frontend: Utilities > Driver update; device details, current/offered version, publisher, risk, result.
- Prove end-to-end: VM atau authorized spare device: inventory vs Device Manager, no driver available, signed applicability, wrong package denied, failed install and reboot; real install jika tersedia.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

## Toolchain specific to this sprint
- Libraries: windows bindings untuk WUA COM, SetupAPI, Configuration Manager, filesystem dan volume; tokio blocking worker untuk COM dengan apartment lifecycle yang benar; rusqlite/action journal, serde; tidak perlu optimizer framework baru.
- Tools: PowerShell, Device Manager, Windows Update Settings, pnputil untuk inventory/cross-check, Process Monitor di lab, Sysinternals Disk Usage/SDelete hanya referensi; VM snapshots dan disposable test volumes.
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
Create the next available `revisions/Revision_NN/` (not necessarily number 6). Save OVERVIEW.md, PLAN.md, TOOLCHAIN.md, REGRESSION_AUDIT.md, BACKEND_IMPLEMENTATION.md, FRONTEND_INTEGRATION.md, ARCHITECTURE_DELTA.md, IPC_SCHEMA_DELTA.md, SECURITY_REVIEW.md, PERFORMANCE_REPORT.md, TEST_RESULTS.md, REQUIREMENTS_TRACEABILITY.md, ACCEPTANCE.md, CHANGELOG.md, HANDOFF.md. Use evidence/screenshots, evidence/raw-logs, evidence/test-results, evidence/benchmarks and evidence/diagrams. Include native test environment and commit identifiers; don't create fake files for missing evidence. Canonical production code remains at root; revision snapshots are historical.

## Acceptance checklist
- [ ] Prior sprint P0 regression executed and blocking dependencies resolved or reported.
- [ ] E08-F01: Optimizer — native acceptance evidence recorded.
- [ ] E08-F02: Storage and startup — native acceptance evidence recorded.
- [ ] E08-F03: File shredder — native acceptance evidence recorded.
- [ ] E08-F04: Windows Update — native acceptance evidence recorded.
- [ ] E08-F05: Driver inventory and update — native acceptance evidence recorded.
- [ ] Every in-scope frontend interaction connected to actual backend or explicitly unavailable.
- [ ] Authorization, failure, rollback, restart, offline and performance tests relevant to scope executed.
- [ ] Anti AI Slop, accessibility, architecture, security, dependency and independent review performed as appropriate.
- [ ] RTM, revision evidence, focused commit and handoff completed.
- [ ] Sprint gate: Maintenance actions terbukti aman pada fixtures; WUA/driver real installation hanya VERIFIED bila benar-benar diuji.

Final report: feature ID, requirement, expected/actual, test command and exit code, evidence path, status, blockers, residual risk, owner and next step. Never claim VERIFIED from build success alone. Do not self-approve missing security/signing gates. Do not automatically publish or push.
