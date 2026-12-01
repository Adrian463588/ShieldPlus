# ShieldPlus — Execution Prompt Sprint 02: Continuous Protection, USB & Background Monitoring

Act as Principal Architect, Product Manager, Business System Analyst, Senior Rust/Tauri and Windows Endpoint Security Engineer, UI/UX Engineer, QA Lead and DevSecOps Engineer. Continue existing repository; read AGENTS.md and [PRD](PRD_SPRINT_02.md) before editing. Use Revision 02 IDs and latest approved delta.

## Objective and stop condition
Proteksi monitoring berkelanjutan tanpa UI terbuka, dengan event dan hasil scanning yang dapat diaudit. Entry: S1 core scanner, verified updates, service IPC, quarantine and persistence stable. Scope: Windows service reliability, filesystem monitoring, USB auto scan, scheduler, resource profiles, actual UI. Non-goals: Tidak firewall S3, ransomware enforcement S4, kernel minifilter atau klaim pre-execution protection. Stop at acceptance gate; no automatic next sprint.

## Execution sequence
1. Inspect Git status, actual source, existing docs, tool versions, prior evidence and Windows lab. Preserve user edits. Establish baseline commit and feature-to-UI/backend/test mapping. For S0 audit docs and existing scaffold; for S1 rerun S0 foundation and design gates; for S2 rerun all S1 P0 and relevant E00 gates. Repair blockers first, continue independent work only.
2. Spec Kit baseline/constitution, OpenSpec delta and Superpowers plan/TDD. Assign owners and actual estimates; record business rules, acceptance, ADR and security impact before implementing. Do not duplicate specs.
3. Implement smallest complete slice in dependency order. S0 produces designs, contracts and minimal spikes; S1/S2 connect UI → typed IPC → service → actual engine/OS → persistence → UI. No production mocks. Reuse modules and preserve existing UI.

## Sprint-specific implementation
### Continuous service and event design
- Pipeline: native event → normalize → bounded queue/coalesce → policy and file readiness → identity revalidation → existing scanner → verdict → approved response → journal/DB → notification/snapshot. Overflow is explicit degraded coverage; reconcile bounded scope; record checkpoint and restart gap. Never treat watcher delivery as guaranteed.
- Service: SCM lifecycle, restricted identity, heartbeat and worker health, crash backoff, sleep/resume, restart and graceful shutdown; named pipe ACL + token-derived identity; remote rejection, operation authorization and per-user data scope. Test UI close/reopen without stopping worker; do not expose service as remote control.
- USB: register before enumeration, dedupe arrival/volume events, stable device and volume IDs, mount readiness retry, removable storage classification, cancellation token per volume, remove safely. No autorun; ask/auto/manual policy explicit. USB scan not equivalent to access blocking.
- Scheduler: one persistent authority, timezone plus UTC due time, idempotent occurrence key, explicit DST and missed-run policy; recover jobs after restart, coalesce duplicate scans. Signature updates reuse S1 verified updater.
- DB: reuse scan_job, schedule, event, settings, action_journal, quarantine and existing generation. Add device history/monitoring policy only if justified; migrations preserve S1 records. Store trigger/source, coverage and correlation ID. Retain only necessary event metadata; no content collection by default.
- IPC: get_protection_health(), update_monitor_policy(expected_revision), list_devices(), request_device_scan(volume_id), schedule CRUD, set_resource_profile(), snapshot + sequence. Validate caller and scope; config desired/effective distinct. UI green only for verified capability and healthy coverage, never claims kernel RTP. Threat response uses same quarantine rules as S1; critical system files not auto-remediated solely on heuristic.

### E04-F01 — File monitoring
- Implement: Event-driven monitoring approved directories via ReadDirectoryChangesW/notify; normalize, debounce, bounded queue, readiness, reuse scan pipeline.
- Safety / alternative paths: Overflow triggers bounded reconciliation; record coverage gaps; revalidate changed files; avoid scanner/vault event loops; no pre-access blocking claim.
- UI: Protection > monitored scope, actual status, gaps and events.
- Verify: Create/write/rename/move benign fixtures; overflow, burst, locked file, watcher restart and deterministic detection; verify job/DB/UI correlation.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E04-F02 — USB auto scan
- Implement: Register device notifications, enumerate existing devices, resolve device/volume identity, wait mount readiness, apply auto/ask/manual policy and scan.
- Safety / alternative paths: Not all USB is storage; no autorun; dedupe notifications; removal yields Partial/Cancelled; no drive-letter-only identity.
- UI: USB protection, connected devices, progress, history, policy.
- Verify: Physical USB arrival/removal midscan, multi-partition, multiple devices, reconnect, locked volume; actual evidence from Windows.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E04-F03 — Scheduler
- Implement: Persistent scheduler for quick/full/custom and updates; next run, missed policy, dedupe, recovery when UI closed.
- Safety / alternative paths: One scheduler authority; explicit timezone/DST policy; no duplicate full scans; coordinate cancel and restart.
- UI: Scheduler CRUD, next run, actual history, missed reason.
- Verify: Scheduled execution with UI closed; service reboot, sleep/resume, clock/DST fixture, duplicate execution prevention.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E04-F04 — Resource profiles
- Implement: Balanced/performance/battery/gaming profiles with bounded CPU, IO, concurrency and queue prioritization.
- Safety / alternative paths: No silent protection disable; deferred coverage and backlog visible; resource limits not security bypass.
- UI: Settings > profiles, actual effective state and throttling.
- Verify: Measure whole process tree idle/load, battery simulation or physical test, foreground responsiveness, backlog and profile transitions.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

## Toolchain
- Libraries: windows, windows-service, notify or direct Win32 (choose one), tokio, serde, rusqlite, tracing; reuse existing scanner/update adapters.
- Tools: SCM/sc.exe query, Event Viewer, Windows device APIs, physical USB, WPR/WPA, PowerShell read-only diagnostics, tauri-driver, cargo-nextest.
- Skills/MCP: Windows/Rust/Tauri skills, Superpowers systematic debugging, security audit, performance testing, Ponytail, Context7, Playwright/GitHub MCP scoped.
- Read PRD references and verify versions, permissions, licenses; no speculative dependency.

## Governance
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
Allocate next `revisions/Revision_NN/`. Save OVERVIEW.md, PLAN.md, TOOLCHAIN.md, REGRESSION_AUDIT.md, ARCHITECTURE_DELTA.md, IPC_SCHEMA_DELTA.md, BACKEND_IMPLEMENTATION.md, FRONTEND_INTEGRATION.md, SECURITY_REVIEW.md, PERFORMANCE_REPORT.md, TEST_RESULTS.md, REQUIREMENTS_TRACEABILITY.md, ACCEPTANCE.md, CHANGELOG.md, HANDOFF.md. For S0 additionally CONSTITUTION.md, COMPETITOR_ANALYSIS.md, USER_FLOW.md, SCREEN_INVENTORY.md, WIREFRAME.md, DESIGN_SYSTEM.md, TECHNICAL_FEASIBILITY.md plus editable wireframes/prototypes/design-tokens. For S1 additionally scanner/update/quarantine evidence and migration report. For S2 additionally CONTINUOUS_PROTECTION.md, USB_PROTECTION.md, WINDOWS_SERVICE.md, SCHEDULER.md and event coverage report. Save evidence/screenshots, raw-logs, test-results, benchmarks, diagrams. Use only actual evidence; not applicable artifacts may be marked N/A with explanation. No source duplication.

## Acceptance checklist
- [ ] Entry gate and applicable regressions verified.
- [ ] E04-F01 — File monitoring: actual acceptance evidence or explicit blocker.
- [ ] E04-F02 — USB auto scan: actual acceptance evidence or explicit blocker.
- [ ] E04-F03 — Scheduler: actual acceptance evidence or explicit blocker.
- [ ] E04-F04 — Resource profiles: actual acceptance evidence or explicit blocker.
- [ ] UI/UX, security, dependency and relevant performance reviews complete.
- [ ] RTM, revision and handoff complete; focused local commits.
- [ ] Gate: Empat P0 E04 plus S1 regression dan remaining E00 lifecycle acceptance; physical USB dan service restart evidence diperlukan.

Final report per requirement: expected/actual, environment, command/exit code, evidence path, status VERIFIED/FAILED/BLOCKED/NOT RUN, owner, risk and next action. For S0 distinguish foundation deliverable from production acceptance; do not self-approve missing security gates. Merge/push only authorized. Stop at current sprint gate.
