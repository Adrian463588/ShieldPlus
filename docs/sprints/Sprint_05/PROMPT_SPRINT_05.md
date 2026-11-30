# ShieldPlus — Execution Prompt Sprint 05: Privacy, Vulnerability & Advanced Security

Act as Principal Architect, Product Manager, Business System Analyst, Senior Rust/Tauri and Windows Endpoint Security Engineer, UI/UX Engineer, QA Lead and DevSecOps Engineer. Execute the existing ShieldPlus repository, not a new project. Read AGENTS.md and [PRD Sprint 05](PRD_SPRINT_05.md) before any change. Follow canonical Revision 02 feature IDs and the latest accepted repository delta.

## Objective and stop condition
Memberikan visibility privasi dan posture keamanan berbasis bukti, bukan klaim universal. Preserve all working functionality and frontend. Entry gate: E05 DNS/browser dan E06 telemetry memiliki status capability yang jelas; signed feed pipeline tersedia. Scope: Privacy inventory, local parental rules, vulnerability assessment; advanced memory/rootkit/exploit hanya supported assessment atau gated research. Stop at Sprint 5 acceptance; do not proceed automatically to the next sprint or release.

## Execution order
1. Inspect git status, source tree, previous revisions, tool inventory and actual Windows test environment. Map every existing feature and UI control in scope to backend, IPC, persistence, and tests. Record baseline commit and blockers. Rerun Sprint 1–4 P0 regression (ClamAV/YARA-X, scan/updates/quarantine/history, service, USB, scheduler, frontend and other accepted capabilities). Repair blocking defects first; if missing dependencies, mark dependent requirements BLOCKED and continue independent work only.
2. Use Spec Kit baseline + OpenSpec delta + Superpowers planning/TDD. Write feature acceptance tests before code, threat model and ADRs for new privileged operations; assign owners, dependencies and estimates based on actual repo. Coordinate migrations/IPC with one integrator.
3. Implement the following slices one at a time: UI action/event → validated typed IPC → Rust service → native adapter → actual result → persistence/audit → UI snapshot/notification. Reuse existing scanner, policy, update and database modules. No redundant engine or speculative framework.

### Implement E07-F01 — Camera/mic privacy
- Backend: Tampilkan status permission dan aktivitas kamera/mikrofon dari API/telemetry yang didokumentasikan pada build Windows target; deep link ke Settings jika kontrol langsung tidak tersedia.
- Safety and negative paths: Tidak merekam audio/video; tidak mengandalkan registry internal sebagai kontrak resmi; unsupported atau unknown ditampilkan, bukan inactive.
- Frontend: Privacy > Camera/Microphone; source, time, coverage, link settings.
- Prove end-to-end: Uji aplikasi benign dengan consent kamera/mikrofon, permission denial, OS build berbeda dan unavailable telemetry; verifikasi tidak ada capture payload.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E07-F02 — Local parental filtering
- Backend: Local parental domain/category filtering memakai policy engine Sprint 3; jadwal opsional jika baseline mendukung, exceptions dan admin authorization.
- Safety and negative paths: Tidak ada remote tracking, penyimpanan isi browsing atau klaim tamper-proof; tampilkan batasan DoH/browser/profile.
- Frontend: Privacy > Family filtering; policy editor, categories, scope, exceptions.
- Prove end-to-end: Uji domain sintetis blocked/allowed, unauthorized policy edit, restart, clock change jika ada jadwal, bypass coverage.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E07-F03 — Secure browsing and antispam
- Backend: Secure browsing guidance dan anti-tracker reuse extension; feasibility antispam hanya pada integration yang jelas dan consent.
- Safety and negative paths: Tidak membangun banking browser palsu; tidak mengakses email/kredensial atau intercept TLS; antispam unavailable bila belum tervalidasi.
- Frontend: Privacy > Secure browsing; supported browsers, recommendations, availability.
- Prove end-to-end: Uji tracker fixture, extension absent, permission denied; review guidance dan privacy; jika spike email tidak tersedia catat BLOCKED/NOT RUN.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E07-F04 — Vulnerability inventory
- Backend: Inventaris OS build, patch, aplikasi dan versi melalui documented interfaces; cocokkan advisory vendor/NVD dengan identifier/version range, confidence dan feed freshness; prioritaskan patch guidance.
- Safety and negative paths: CPE/name fuzzy match bukan bukti kerentanan; unknown version tidak dianggap aman; jangan eksploitasi target; tidak upload inventory.
- Frontend: Vulnerability > findings; severity, evidence, confidence, source, remediation link.
- Prove end-to-end: Fixture versi vulnerable/fixed/unknown, vendor advisory override, stale feed, corrupted update, offline mode, duplicate apps dan policy denied.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E07-F05 — Memory/rootkit/exploit assessment
- Backend: Mulai dari audit supported OS mitigations, Secure Boot/HVCI/Defender health dan exploit protection configuration; memory/rootkit inspection feasibility dengan supported read-only API dan scope authorized.
- Safety and negative paths: Tidak dump memori proses sensitif, tidak bypass protected process atau kernel access; tidak mengklaim rootkit absence; tidak menonaktifkan mitigasi.
- Frontend: Protection > Advanced assessment; observed settings, unsupported, limitations.
- Prove end-to-end: Test posture known on/off menggunakan lab konfigurasi yang sudah tersedia, access denied, unsupported capability; independent validation sebelum advanced feature enabled.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

## Toolchain specific to this sprint
- Libraries: windows bindings, serde, rusqlite, reqwest/rustls, url; version parsing vendor-specific (semver hanya untuk software yang memakainya); reuse browser extension; optional osquery sebagai benchmark referensi, bukan wajib.
- Tools: Windows Settings, Get-ComputerInfo/Get-HotFix sebagai cross-check bukan inventaris lengkap, PowerShell Get-ProcessMitigation, Windows Security UI, browser devtools, NVD API dan Microsoft Security Update Guide; local fixture advisory.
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
Create the next available `revisions/Revision_NN/` (not necessarily number 5). Save OVERVIEW.md, PLAN.md, TOOLCHAIN.md, REGRESSION_AUDIT.md, BACKEND_IMPLEMENTATION.md, FRONTEND_INTEGRATION.md, ARCHITECTURE_DELTA.md, IPC_SCHEMA_DELTA.md, SECURITY_REVIEW.md, PERFORMANCE_REPORT.md, TEST_RESULTS.md, REQUIREMENTS_TRACEABILITY.md, ACCEPTANCE.md, CHANGELOG.md, HANDOFF.md. Use evidence/screenshots, evidence/raw-logs, evidence/test-results, evidence/benchmarks and evidence/diagrams. Include native test environment and commit identifiers; don't create fake files for missing evidence. Canonical production code remains at root; revision snapshots are historical.

## Acceptance checklist
- [ ] Prior sprint P0 regression executed and blocking dependencies resolved or reported.
- [ ] E07-F01: Camera/mic privacy — native acceptance evidence recorded.
- [ ] E07-F02: Local parental filtering — native acceptance evidence recorded.
- [ ] E07-F03: Secure browsing and antispam — native acceptance evidence recorded.
- [ ] E07-F04: Vulnerability inventory — native acceptance evidence recorded.
- [ ] E07-F05: Memory/rootkit/exploit assessment — native acceptance evidence recorded.
- [ ] Every in-scope frontend interaction connected to actual backend or explicitly unavailable.
- [ ] Authorization, failure, rollback, restart, offline and performance tests relevant to scope executed.
- [ ] Anti AI Slop, accessibility, architecture, security, dependency and independent review performed as appropriate.
- [ ] RTM, revision evidence, focused commit and handoff completed.
- [ ] Sprint gate: Privacy dan vulnerability findings memiliki bukti/coverage; unsupported advanced features tidak aktif dan tidak diklaim.

Final report: feature ID, requirement, expected/actual, test command and exit code, evidence path, status, blockers, residual risk, owner and next step. Never claim VERIFIED from build success alone. Do not self-approve missing security/signing gates. Do not automatically publish or push.
