# ShieldPlus — Execution Prompt Sprint 01: Core Antivirus, Backend & Frontend Integration

Act as Principal Architect, Product Manager, Business System Analyst, Senior Rust/Tauri and Windows Endpoint Security Engineer, UI/UX Engineer, QA Lead and DevSecOps Engineer. Continue existing repository; read AGENTS.md and [PRD](PRD_SPRINT_01.md) before editing. Use Revision 02 IDs and latest approved delta.

## Objective and stop condition
Mengubah UI menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan. Entry: S0 foundation accepted; native Windows lab, toolchain, approved architecture and UI. Scope: Rust service, worker, ClamAV/YARA-X, Quick/Full/Custom/Smart, quarantine, update, SQLite dan native UI integration. Non-goals: Tidak continuous monitoring/USB enforcement, firewall, kernel driver atau cloud backend. Stop at acceptance gate; no automatic next sprint.

## Execution sequence
1. Inspect Git status, actual source, existing docs, tool versions, prior evidence and Windows lab. Preserve user edits. Establish baseline commit and feature-to-UI/backend/test mapping. For S0 audit docs and existing scaffold; for S1 rerun S0 foundation and design gates; for S2 rerun all S1 P0 and relevant E00 gates. Repair blockers first, continue independent work only.
2. Spec Kit baseline/constitution, OpenSpec delta and Superpowers plan/TDD. Assign owners and actual estimates; record business rules, acceptance, ADR and security impact before implementing. Do not duplicate specs.
3. Implement smallest complete slice in dependency order. S0 produces designs, contracts and minimal spikes; S1/S2 connect UI → typed IPC → service → actual engine/OS → persistence → UI. No production mocks. Reuse modules and preserve existing UI.

## Sprint-specific implementation
### Backend integration details
- Architecture: unprivileged WebView → narrow Tauri command → authenticated local named pipe → Rust service → bounded restricted worker → ClamAV/YARA-X → SQLite/vault → snapshot/channel. Service sole writer, worker no outbound network; reject remote named pipe clients, derive identity from token; no exposed unauthenticated clamd TCP endpoint. Use verified absolute executable path and argument arrays; no arbitrary command UI.
- Contract proposals (adapt existing names): start_scan(scope, mode, request_id), cancel_scan(job_id), get_scan_snapshot(job_id), list_history(cursor), quarantine(detection_id), restore(item_id, approved_destination), update_check(), update_apply(generation), get_health(). Each result includes typed error, request/operation ID, coverage, generation, timestamp; sensitive actions authorize caller and check idempotency.
- Job states: Queued → Running → Completed/Partial/Failed/Cancelled; pause only if supported. Verdict independent: Detected/Clean/Unknown/Skipped/Error. Counters sum correctly; total unknown uses indeterminate. Channel sequence and snapshot on reconnect.
- DB: scan_job, scan_result, detection, engine_generation, quarantine, exclusion, update_job, event, settings, action_journal, schedule only where needed. Transactions, indexes, FK, retention, migrations and recovery from incomplete journal; no frontend SQL. Keep active generation pinned for each job.
- Windows Service lifecycle and scheduled operation foundation: install in authorized VM, stop/recover, close UI while scan continues, reopen sync. S2 owns continuous watchers and full scheduler. Verify upgrade/uninstall of implemented scope, never delete user data without consent.
- Update trust: verify official FreshClam signatures using upstream supported mechanisms; signed manifests for own bundles; staged generations, atomic pointer swap, compatible rollback, no hidden downgrade; avoid downloading executable from untrusted source. Audit ClamAV GPL obligations and third-party feeds before redistribution.

### E01-F01 — Quick scan
- Implement: Quick Scan memeriksa lokasi risiko yang disetujui seperti downloads, startup, temp melalui pipeline aktual.
- Safety / alternative paths: Scope eksplisit per user; path inaccessible dihitung skipped/unknown; tidak menjalankan file.
- UI: Scan > Quick; actual counters, cancel, report.
- Verify: Fixture benign per lokasi; bandingkan enumerasi dan hasil; uji access denied dan cancellation.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E01-F02 — Full scan
- Implement: Full Scan enumerasi volume lokal yang dapat diakses dengan bounded traversal, archive limits dan resource budget.
- Safety / alternative paths: Jangan follow reparse point secara default; hindari loop; scope/coverage dan file yang tidak diperiksa harus terlihat.
- UI: Scan > Full; indeterminate saat total belum diketahui, summary partial.
- Verify: Volume fixture dengan reparse loop, locked file, large archive; cancel dan verifikasi counters tanpa hang.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E01-F03 — Custom and context scan
- Implement: Custom Scan file/folder/drive melalui picker dan context menu jika tersedia; reuse scanner.
- Safety / alternative paths: Validasi caller, path, handle dan file identity; tidak memakai shell string; context menu hanya milik aplikasi.
- UI: Scan > Custom; picker, invalid path, context action.
- Verify: Unicode/long path, path invalid, multiple targets, context invocation dan uninstall registration.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E01-F04 — Smart scan
- Implement: Smart Scan menggunakan cache berdasarkan identitas, content fingerprint, engine/rule generation dan policy revision.
- Safety / alternative paths: Cache hanya untuk hasil lengkap; perubahan file atau rules invalidasi; jika identitas tidak pasti lakukan scan ulang.
- UI: Scan > Smart; cached vs scanned counters.
- Verify: Ubah isi file dengan ukuran sama, ganti rule generation; buktikan rescan dan cache hit yang sah.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E01-F05 — Multi-engine verdict
- Implement: Integrasikan ClamAV dan YARA-X sebagai worker terisolasi; agregasi verdict per engine beserta version/coverage.
- Safety / alternative paths: Detected bila engine mendeteksi; Clean hanya jika semua required engine selesai tanpa limit/skip; timeout/error bukan clean.
- UI: Engine status, detection details, rule/source and coverage.
- Verify: Benign clean fixture, deterministic YARA rule, EICAR di VM; engine crash/timeout/oversize; catat jika Defender intercepts.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E01-F06 — Scan control and report
- Implement: Job control, actual progress, cancellation, history/report, pause/resume hanya jika supported.
- Safety / alternative paths: Terminal immutable; total unknown indeterminate; cancel tidak menghapus hasil parsial; reconnect snapshot + sequence.
- UI: Scan detail, progress, report/history.
- Verify: Close/reopen UI saat scan; cancel saat busy; duplicate request, stale event, restart recovery dan persistence.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E02-F01 — Quarantine
- Implement: Quarantine sesuai policy dan otorisasi; vault ACL, unique opaque ID, digest, action journal.
- Safety / alternative paths: Revalidate identity sebelum move; no execution; cross-volume copy verify sebelum delete; crash recovery.
- UI: Threat details > quarantine; pending/applied/failed.
- Verify: Disposable detected fixture; crash antara file move dan DB commit; access denied dan identity swap.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E02-F02 — Restore and delete
- Implement: Restore/delete item berdasarkan ID, consent eksplisit, integrity check, safe destination.
- Safety / alternative paths: Tidak overwrite; restore ancaman membutuhkan warning; delete hanya vault item terpilih; journal failure.
- UI: Quarantine detail, restore destination, destructive confirmation.
- Verify: Hash restored cocok, collision tidak overwrite, unauthorized dan corrupted vault ditolak.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E02-F03 — Exclusions
- Implement: CRUD exclusion scoped per user/policy, normalized path dan revision; audit perubahan.
- Safety / alternative paths: Exclusion ditampilkan skipped; jangan default exclude lokasi luas; stale revision conflict.
- UI: Protection > exclusions; preview, add/remove.
- Verify: File excluded terlihat skipped; remove triggers scan; invalid scope dan revision conflict ditolak.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E03-F01 — Signature updates
- Implement: FreshClam official signature update; staged generation, validate, activate and health check.
- Safety / alternative paths: Respect upstream limits; retain last valid generation; update failure/stale status visible.
- UI: Updates > definitions; age, progress, retry.
- Verify: Actual download, activation, network outage, interrupted transfer, engine reload dan offline scan.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E03-F02 — Rule/feed updates
- Implement: Verified YARA rule/feed bundles dengan signed manifest, version, compile check dan source provenance.
- Safety / alternative paths: Reject invalid signature, downgrade dan unsupported license; no remote code execution; no user sample uploads.
- UI: Updates > rules; source/version/last check.
- Verify: Valid benign bundle, malformed rule, bad signature, old version, compile failure preserves active rules.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E03-F03 — Application/engine updates
- Implement: Application dan engine update melalui verified package; stage, activate, health check, rollback compatible version.
- Safety / alternative paths: Separate app updater signature, Authenticode and engine validation; no arbitrary URL; consent/elevation where needed.
- UI: Updates > application/engine; restart required, failed, rollback.
- Verify: Authorized VM test signed test-channel artifact; interruption and failed health; production signing remains S7 gate.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E03-F04 — Offline import
- Implement: Offline import verified signature/rule bundle from local picker, compatibility and generation check.
- Safety / alternative paths: Reject unsigned/untrusted or downgrade; no archive path escape; age visible even offline.
- UI: Updates > offline import; preview, error, actual version.
- Verify: Valid offline bundle, corrupt/unsigned/incompatible input, path traversal fixture; old generation remains usable.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

## Toolchain
- Libraries: windows, windows-service, tokio, serde, thiserror, rusqlite, tracing, yara-x, sha2, reqwest/rustls as needed; ClamAV/FreshClam as verified separate process.
- Tools: ClamAV CLI/daemon after transport ADR; FreshClam, EICAR, Cargo, cargo-nextest, cargo-audit, cargo-deny, cargo-llvm-cov, tauri-driver/Edge WebDriver, Playwright.
- Skills/MCP: Rust/Tauri skills, Superpowers TDD/debugging, security audit, Ponytail, Context7, Playwright MCP, GitHub MCP scoped; design skill only for changed screens.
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
- [ ] E01-F01 — Quick scan: actual acceptance evidence or explicit blocker.
- [ ] E01-F02 — Full scan: actual acceptance evidence or explicit blocker.
- [ ] E01-F03 — Custom and context scan: actual acceptance evidence or explicit blocker.
- [ ] E01-F04 — Smart scan: actual acceptance evidence or explicit blocker.
- [ ] E01-F05 — Multi-engine verdict: actual acceptance evidence or explicit blocker.
- [ ] E01-F06 — Scan control and report: actual acceptance evidence or explicit blocker.
- [ ] E02-F01 — Quarantine: actual acceptance evidence or explicit blocker.
- [ ] E02-F02 — Restore and delete: actual acceptance evidence or explicit blocker.
- [ ] E02-F03 — Exclusions: actual acceptance evidence or explicit blocker.
- [ ] E03-F01 — Signature updates: actual acceptance evidence or explicit blocker.
- [ ] E03-F02 — Rule/feed updates: actual acceptance evidence or explicit blocker.
- [ ] E03-F03 — Application/engine updates: actual acceptance evidence or explicit blocker.
- [ ] E03-F04 — Offline import: actual acceptance evidence or explicit blocker.
- [ ] UI/UX, security, dependency and relevant performance reviews complete.
- [ ] RTM, revision and handoff complete; focused local commits.
- [ ] Gate: Semua 13 P0 memiliki native evidence; E00 lifecycle/installer residual ditutup sesuai scope; production signing tetap S7.

Final report per requirement: expected/actual, environment, command/exit code, evidence path, status VERIFIED/FAILED/BLOCKED/NOT RUN, owner, risk and next action. For S0 distinguish foundation deliverable from production acceptance; do not self-approve missing security gates. Merge/push only authorized. Stop at current sprint gate.
