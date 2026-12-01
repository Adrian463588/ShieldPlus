# ShieldPlus — PRD Sprint 02: Continuous Protection, USB & Background Monitoring

Status: Proposed / NOT RUN | Baseline: Revision 02 | Windows 11 x64 | Owner: PO/BSA (assignment pending)

## 1. Executive overview
Local-first open-source Windows security suite, Rust/Tauri, no VPN, mandatory cloud, account, ads or subscription. Preserve existing features and Windows security controls.

**Problem/value:** Proteksi monitoring berkelanjutan tanpa UI terbuka, dengan event dan hasil scanning yang dapat diaudit.

**Epic:** E04. **Entry dependency:** S1 core scanner, verified updates, service IPC, quarantine and persistence stable.

**In scope:** Windows service reliability, filesystem monitoring, USB auto scan, scheduler, resource profiles, actual UI.

**Out of scope:** Tidak firewall S3, ransomware enforcement S4, kernel minifilter atau klaim pre-execution protection.

## 2. Business objectives and stakeholders
PO owns scope and acceptance; BSA owns actor/flow/business rules/RTM; architect owns contracts; Rust/Windows engineers backend; UI engineer design and integration; QA independent verification; security reviewer risk approval; DevSecOps build and packaging. Local user and administrator are distinct actors; elevation only when justified.
- Target 100% in-scope P0 acceptance with evidence; S0 separates foundation acceptance from deferred production features.
- Zero unresolved critical security/data loss defects; no regression in accepted features. Track requirement coverage, failure recovery, usability and performance.
- AS-IS: inspect repository and evidence; never assume completed sprint. TO-BE: Windows service reliability, filesystem monitoring, USB auto scan, scheduler, resource profiles, actual UI.
- Estimates/owners/dates assigned after discovery; do not fabricate velocity.

## 3. Epic and functional requirements
### E04-F01 — File monitoring (P0)
- **User story:** Sebagai Pengguna/service, saya membutuhkan File monitoring agar proteksi monitoring berkelanjutan tanpa ui terbuka, dengan event dan hasil scanning yang dapat diaudit.
- **Baseline acceptance:** Create/write/rename triggers actual scan; overflow forces rescan; no pre-access claim
- **Functional requirement:** Event-driven monitoring approved directories via ReadDirectoryChangesW/notify; normalize, debounce, bounded queue, readiness, reuse scan pipeline.
- **Business rules / alternative flow:** Overflow triggers bounded reconciliation; record coverage gaps; revalidate changed files; avoid scanner/vault event loops; no pre-access blocking claim.
- **UI and integration:** Protection > monitored scope, actual status, gaps and events.
- **Acceptance / E04-F01-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Create/write/rename/move benign fixtures; overflow, burst, locked file, watcher restart and deterministic detection; verify job/DB/UI correlation.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E04-F02 — USB auto scan (P0)
- **User story:** Sebagai Pengguna/service, saya membutuhkan USB auto scan agar proteksi monitoring berkelanjutan tanpa ui terbuka, dengan event dan hasil scanning yang dapat diaudit.
- **Baseline acceptance:** Physical USB fixture scanned; removal cancels or yields partial; never autorun
- **Functional requirement:** Register device notifications, enumerate existing devices, resolve device/volume identity, wait mount readiness, apply auto/ask/manual policy and scan.
- **Business rules / alternative flow:** Not all USB is storage; no autorun; dedupe notifications; removal yields Partial/Cancelled; no drive-letter-only identity.
- **UI and integration:** USB protection, connected devices, progress, history, policy.
- **Acceptance / E04-F02-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Physical USB arrival/removal midscan, multi-partition, multiple devices, reconnect, locked volume; actual evidence from Windows.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E04-F03 — Scheduler (P0)
- **User story:** Sebagai Pengguna/service, saya membutuhkan Scheduler agar proteksi monitoring berkelanjutan tanpa ui terbuka, dengan event dan hasil scanning yang dapat diaudit.
- **Baseline acceptance:** Reboot and DST tests; duplicate execution prevented
- **Functional requirement:** Persistent scheduler for quick/full/custom and updates; next run, missed policy, dedupe, recovery when UI closed.
- **Business rules / alternative flow:** One scheduler authority; explicit timezone/DST policy; no duplicate full scans; coordinate cancel and restart.
- **UI and integration:** Scheduler CRUD, next run, actual history, missed reason.
- **Acceptance / E04-F03-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Scheduled execution with UI closed; service reboot, sleep/resume, clock/DST fixture, duplicate execution prevention.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E04-F04 — Resource profiles (P0)
- **User story:** Sebagai Pengguna, saya membutuhkan Resource profiles agar proteksi monitoring berkelanjutan tanpa ui terbuka, dengan event dan hasil scanning yang dapat diaudit.
- **Baseline acceptance:** Throttle load under profile; baseline remains enabled
- **Functional requirement:** Balanced/performance/battery/gaming profiles with bounded CPU, IO, concurrency and queue prioritization.
- **Business rules / alternative flow:** No silent protection disable; deferred coverage and backlog visible; resource limits not security bypass.
- **UI and integration:** Settings > profiles, actual effective state and throttling.
- **Acceptance / E04-F04-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Measure whole process tree idle/load, battery simulation or physical test, foreground responsiveness, backlog and profile transitions.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

## 4. System analysis and architecture
```mermaid
flowchart LR
 A[User or OS event] --> B[UI or native adapter]
 B --> C[Validated contract and policy]
 C --> D[Rust service or foundation spike]
 D --> E[Actual engine or Windows adapter]
 E --> F[Result and coverage]
 F --> G[(SQLite and audit)]
 F --> H[Error or degraded state]
 G --> I[UI snapshot]
 H --> I
```
Diagram target; S0 only validates minimal slices, not production engine.
### Continuous service and event design
- Pipeline: native event → normalize → bounded queue/coalesce → policy and file readiness → identity revalidation → existing scanner → verdict → approved response → journal/DB → notification/snapshot. Overflow is explicit degraded coverage; reconcile bounded scope; record checkpoint and restart gap. Never treat watcher delivery as guaranteed.
- Service: SCM lifecycle, restricted identity, heartbeat and worker health, crash backoff, sleep/resume, restart and graceful shutdown; named pipe ACL + token-derived identity; remote rejection, operation authorization and per-user data scope. Test UI close/reopen without stopping worker; do not expose service as remote control.
- USB: register before enumeration, dedupe arrival/volume events, stable device and volume IDs, mount readiness retry, removable storage classification, cancellation token per volume, remove safely. No autorun; ask/auto/manual policy explicit. USB scan not equivalent to access blocking.
- Scheduler: one persistent authority, timezone plus UTC due time, idempotent occurrence key, explicit DST and missed-run policy; recover jobs after restart, coalesce duplicate scans. Signature updates reuse S1 verified updater.
- DB: reuse scan_job, schedule, event, settings, action_journal, quarantine and existing generation. Add device history/monitoring policy only if justified; migrations preserve S1 records. Store trigger/source, coverage and correlation ID. Retain only necessary event metadata; no content collection by default.
- IPC: get_protection_health(), update_monitor_policy(expected_revision), list_devices(), request_device_scan(volume_id), schedule CRUD, set_resource_profile(), snapshot + sequence. Validate caller and scope; config desired/effective distinct. UI green only for verified capability and healthy coverage, never claims kernel RTP. Threat response uses same quarantine rules as S1; critical system files not auto-remediated solely on heuristic.

## 5. Tools, skills, libraries and MCP
| Category | Candidates and use |
|---|---|
| Runtime | windows, windows-service, notify or direct Win32 (choose one), tokio, serde, rusqlite, tracing; reuse existing scanner/update adapters. |
| CLI/native tooling | SCM/sc.exe query, Event Viewer, Windows device APIs, physical USB, WPR/WPA, PowerShell read-only diagnostics, tauri-driver, cargo-nextest. |
| Skills/MCP | Windows/Rust/Tauri skills, Superpowers systematic debugging, security audit, performance testing, Ponytail, Context7, Playwright/GitHub MCP scoped. |
| Shared | Caveman, RTK, Karpathy, Ponytail; underscore_party only if exact identity verified; Rustfmt/Clippy; existing tool registry |

Pin compatible versions after discovery, audit licenses and provenance, record unavailable tools; no mandatory paid runtime. Development MCP never shipped.

## 6. Sprint backlog and dependencies
| Work package | Owner | Dependency | Exit |
|---|---|---|---|
| WP0 discovery/regression | BSA + QA | prior revision | mapped requirements, evidence and blockers |
| WP1 spec/architecture | architect/security | WP0 | approved delta, acceptance, ADR |
| WP2 design/contracts | UI + integrator | WP1 | UI states and typed contracts |
| WP3 vertical slices | engineers | WP2 | requirement-specific deliverables below |
| WP4 verification | QA/security | WP3 | native tests, review, performance |
| WP5 acceptance/handoff | PO + integrator | WP4 | RTM, revision, focused commits |

Implement in dependency order, not ID order where dependencies conflict. S0: discovery → flows → low-fi → high-fi MVP → architecture/spikes → scaffold/review. S1: contracts/storage/service → engines and trusted definitions → scan modes → quarantine/update/history → UI and regression. S2: service recovery → watcher/USB → scheduler/profiles → UI and tests. Apply only current sprint branch of this sequence.

## 7. Risk register
| Risk | Impact | Mitigation / owner |
|---|---|---|
| Prior sprint incomplete | High | QA regression; block dependent work |
| Tool unavailable / license incompatible | High | Architect verify upstream; local fallback; no unauthorized redistribution |
| False protected state / fake results | Critical | backend source of truth; QA negative tests |
| Privilege or file race | Critical | security review, restricted service, identity validation, journal |
| Windows lab unavailable | High | native acceptance BLOCKED; no browser-only substitute |
| Resource regression | High | measure process tree and compare budgets; bounded workers |
| Signing or upstream update failure | High | verified staging, last-known-good; no bypass |

## 8. Governance and nonfunctional requirements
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

## 9. UAT and traceability
| Feature | Test ID | Priority | Evidence | Status |
|---|---|---|---|---|
| E04-F01 | E04-F01-UAT | P0 | Pending | NOT RUN |
| E04-F02 | E04-F02-UAT | P0 | Pending | NOT RUN |
| E04-F03 | E04-F03-UAT | P0 | Pending | NOT RUN |
| E04-F04 | E04-F04-UAT | P0 | Pending | NOT RUN |

## 10. Acceptance and handoff
**Gate:** Empat P0 E04 plus S1 regression dan remaining E00 lifecycle acceptance; physical USB dan service restart evidence diperlukan.

- [ ] Entry dependency verified or blockers recorded.
- [ ] All scoped requirements traced to actual deliverables and evidence.
- [ ] Security, accessibility, architecture and relevant regression reviewed.
- [ ] NFR measurements recorded or explicitly not applicable/blocked.
- [ ] Next numbered revision contains report, tests, risks, handoff and focused commits.
- [ ] PO/security acceptance recorded; no automatic publish or next sprint.

## 11. References
- https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-readdirectorychangesw
- https://learn.microsoft.com/en-us/windows-hardware/drivers/install/best-practices-win32services-interacting-with-devices
- https://learn.microsoft.com/en-us/windows/win32/services/service-security-and-access-rights
- https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights
- https://docs.clamav.net/manual/OnAccess.html
- https://v2.tauri.app/develop/tests/webdriver/
