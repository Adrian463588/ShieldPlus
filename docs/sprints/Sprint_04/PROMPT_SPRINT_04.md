# ShieldPlus — Execution Prompt Sprint 04: Ransomware, Behavioral Detection & Advanced RTP

Act as Principal Architect, Product Manager, Business System Analyst, Senior Rust/Tauri and Windows Endpoint Security Engineer, UI/UX Engineer, QA Lead and DevSecOps Engineer. Execute the existing ShieldPlus repository, not a new project. Read AGENTS.md and [PRD Sprint 04](PRD_SPRINT_04.md) before any change. Follow canonical Revision 02 feature IDs and the latest accepted repository delta.

## Objective and stop condition
Mendeteksi perilaku mencurigakan dengan bukti dan mengembangkan jalur on-access yang aman. Preserve all working functionality and frontend. Entry gate: E01–E05 lolos regression; file identity, quarantine journal, bounded queues dan service recovery sudah berfungsi. Scope: Behavioral alert dan remediation terbatas; minifilter adalah jalur gated, bukan syarat memaksa driver unsigned ke host. Stop at Sprint 4 acceptance; do not proceed automatically to the next sprint or release.

## Execution order
1. Inspect git status, source tree, previous revisions, tool inventory and actual Windows test environment. Map every existing feature and UI control in scope to backend, IPC, persistence, and tests. Record baseline commit and blockers. Rerun Sprint 1–3 P0 regression (ClamAV/YARA-X, scan/updates/quarantine/history, service, USB, scheduler, frontend and other accepted capabilities). Repair blocking defects first; if missing dependencies, mark dependent requirements BLOCKED and continue independent work only.
2. Use Spec Kit baseline + OpenSpec delta + Superpowers planning/TDD. Write feature acceptance tests before code, threat model and ADRs for new privileged operations; assign owners, dependencies and estimates based on actual repo. Coordinate migrations/IPC with one integrator.
3. Implement the following slices one at a time: UI action/event → validated typed IPC → Rust service → native adapter → actual result → persistence/audit → UI snapshot/notification. Reuse existing scanner, policy, update and database modules. No redundant engine or speculative framework.

### Implement E06-F01 — Ransomware monitoring
- Backend: Korelasi event file dan proses dalam jendela waktu terbatas; indikator burst perubahan/rename, perubahan ekstensi dan pola aktivitas; rule version dan evidence per alert.
- Safety and negative paths: Heuristik tidak sama dengan malware terkonfirmasi; alert-only default untuk sinyal lemah; jangan akses isi dokumen untuk telemetry.
- Frontend: Protection > Behavior; timeline, confidence, alasan, coverage, policy.
- Prove end-to-end: Simulator benign hanya pada direktori disposable: banyak rename/write; bandingkan backup, build, kompresi normal; ukur false alerts, missed events dan alert latency.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E06-F02 — Cryptomining and persistence
- Backend: Gunakan ETW/provider terdokumentasi dan inventory startup untuk indikator persistence serta resource abuse; korelasikan identitas proses, publisher dan konteks.
- Safety and negative paths: CPU tinggi saja tidak membuktikan mining; jangan kill proses otomatis atau mengubah startup tanpa otorisasi; telemetry gap → Unknown.
- Frontend: Protection > Suspicious activity; evidence, review, dismiss dan audit.
- Prove end-to-end: Uji workload CPU tinggi benign, startup fixture, proses singkat/PID reuse, event loss dan reboot; dokumentasikan false positive.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E06-F03 — Native on-access RTP
- Backend: Spike minifilter Filter Manager berdasarkan sample Microsoft; kontrak keputusan user-mode, timeout, coverage operasi, cache invalidation, kompatibilitas dan recovery. Implementasi enforcement hanya setelah ADR dan gate persetujuan.
- Safety and negative paths: Signed production-compatible driver, HVCI, Secure Boot tetap aktif; tidak mengklaim semua akses/eksekusi diblokir; kebijakan timeout/fail-open/fail-closed per operasi ditinjau security reviewer agar tidak memicu deadlock atau lockout.
- Frontend: Protection > On-access; capability matrix, monitoring-only vs enforced, failure dan coverage.
- Prove end-to-end: Disposable VM snapshot; I/O concurrency, paging/locked file, worker/service crash, timeout, unload, reboot, Driver Verifier dan HLK yang relevan; verifikasi signature dan HVCI; tanpa fasilitas signing status BLOCKED.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E06-F04 — Remediation
- Backend: Remediation berbasis policy; reuse quarantine; restore hanya dari vault/backup yang tervalidasi; preview dampak dan audit tindakan.
- Safety and negative paths: Tidak ada blanket process kill, rollback universal atau jaminan decrypt; verifikasi file identity dan hash; consent untuk destructive action.
- Frontend: Threat details > response; review action, confirmation, recovery result.
- Prove end-to-end: Uji quarantine fixture, restore collision, interrupted transaction, no backup available, unauthorized action; tidak mengubah file di luar fixture.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

## Toolchain specific to this sprint
- Libraries: windows, tokio, tracing, serde, rusqlite, yara-x reuse; ETW/TDH bindings; WDK dan shim C minimal hanya jika Rust driver toolchain tidak memenuhi kebutuhan; jangan menambah ML tanpa benchmark.
- Tools: Windows Performance Recorder/Analyzer, ETW tracerpt, Procmon, WinDbg, WDK, fltmc untuk inspeksi, Driver Verifier dan HLK hanya di VM yang disetujui; Microsoft Scanner/AvScan samples; Sigma rules sebagai kandidat mapping telemetry.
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
Create the next available `revisions/Revision_NN/` (not necessarily number 4). Save OVERVIEW.md, PLAN.md, TOOLCHAIN.md, REGRESSION_AUDIT.md, BACKEND_IMPLEMENTATION.md, FRONTEND_INTEGRATION.md, ARCHITECTURE_DELTA.md, IPC_SCHEMA_DELTA.md, SECURITY_REVIEW.md, PERFORMANCE_REPORT.md, TEST_RESULTS.md, REQUIREMENTS_TRACEABILITY.md, ACCEPTANCE.md, CHANGELOG.md, HANDOFF.md. Use evidence/screenshots, evidence/raw-logs, evidence/test-results, evidence/benchmarks and evidence/diagrams. Include native test environment and commit identifiers; don't create fake files for missing evidence. Canonical production code remains at root; revision snapshots are historical.

## Acceptance checklist
- [ ] Prior sprint P0 regression executed and blocking dependencies resolved or reported.
- [ ] E06-F01: Ransomware monitoring — native acceptance evidence recorded.
- [ ] E06-F02: Cryptomining and persistence — native acceptance evidence recorded.
- [ ] E06-F03: Native on-access RTP — native acceptance evidence recorded.
- [ ] E06-F04: Remediation — native acceptance evidence recorded.
- [ ] Every in-scope frontend interaction connected to actual backend or explicitly unavailable.
- [ ] Authorization, failure, rollback, restart, offline and performance tests relevant to scope executed.
- [ ] Anti AI Slop, accessibility, architecture, security, dependency and independent review performed as appropriate.
- [ ] RTM, revision evidence, focused commit and handoff completed.
- [ ] Sprint gate: Behavioral detection terbukti dengan benign fixture; native RTP hanya VERIFIED jika semua gate driver lulus, jika tidak dipisahkan sebagai BLOCKED.

Final report: feature ID, requirement, expected/actual, test command and exit code, evidence path, status, blockers, residual risk, owner and next step. Never claim VERIFIED from build success alone. Do not self-approve missing security/signing gates. Do not automatically publish or push.
