# ShieldPlus — PRD Sprint 01: Core Antivirus, Backend & Frontend Integration

Status: Proposed / NOT RUN | Baseline: Revision 02 | Windows 11 x64 | Owner: PO/BSA (assignment pending)

## 1. Executive overview
Local-first open-source Windows security suite, Rust/Tauri, no VPN, mandatory cloud, account, ads or subscription. Preserve existing features and Windows security controls.

**Problem/value:** Mengubah UI menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan.

**Epic:** E01–E03. **Entry dependency:** S0 foundation accepted; native Windows lab, toolchain, approved architecture and UI.

**In scope:** Rust service, worker, ClamAV/YARA-X, Quick/Full/Custom/Smart, quarantine, update, SQLite dan native UI integration.

**Out of scope:** Tidak continuous monitoring/USB enforcement, firewall, kernel driver atau cloud backend.

## 2. Business objectives and stakeholders
PO owns scope and acceptance; BSA owns actor/flow/business rules/RTM; architect owns contracts; Rust/Windows engineers backend; UI engineer design and integration; QA independent verification; security reviewer risk approval; DevSecOps build and packaging. Local user and administrator are distinct actors; elevation only when justified.
- Target 100% in-scope P0 acceptance with evidence; S0 separates foundation acceptance from deferred production features.
- Zero unresolved critical security/data loss defects; no regression in accepted features. Track requirement coverage, failure recovery, usability and performance.
- AS-IS: inspect repository and evidence; never assume completed sprint. TO-BE: Rust service, worker, ClamAV/YARA-X, Quick/Full/Custom/Smart, quarantine, update, SQLite dan native UI integration.
- Estimates/owners/dates assigned after discovery; do not fabricate velocity.

## 3. Epic and functional requirements
### E01-F01 — Quick scan (P0)
- **User story:** Sebagai Pengguna, saya membutuhkan Quick scan agar mengubah ui menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan.
- **Baseline acceptance:** Fixture in each supported location scanned; skipped paths counted
- **Functional requirement:** Quick Scan memeriksa lokasi risiko yang disetujui seperti downloads, startup, temp melalui pipeline aktual.
- **Business rules / alternative flow:** Scope eksplisit per user; path inaccessible dihitung skipped/unknown; tidak menjalankan file.
- **UI and integration:** Scan > Quick; actual counters, cancel, report.
- **Acceptance / E01-F01-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Fixture benign per lokasi; bandingkan enumerasi dan hasil; uji access denied dan cancellation.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E01-F02 — Full scan (P0)
- **User story:** Sebagai Pengguna/admin, saya membutuhkan Full scan agar mengubah ui menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan.
- **Baseline acceptance:** Access-denied and reparse loops reported; cancellation works
- **Functional requirement:** Full Scan enumerasi volume lokal yang dapat diakses dengan bounded traversal, archive limits dan resource budget.
- **Business rules / alternative flow:** Jangan follow reparse point secara default; hindari loop; scope/coverage dan file yang tidak diperiksa harus terlihat.
- **UI and integration:** Scan > Full; indeterminate saat total belum diketahui, summary partial.
- **Acceptance / E01-F02-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Volume fixture dengan reparse loop, locked file, large archive; cancel dan verifikasi counters tanpa hang.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E01-F03 — Custom and context scan (P0)
- **User story:** Sebagai Pengguna, saya membutuhkan Custom and context scan agar mengubah ui menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan.
- **Baseline acceptance:** Invalid path denied; selected scope scanned; no shell injection
- **Functional requirement:** Custom Scan file/folder/drive melalui picker dan context menu jika tersedia; reuse scanner.
- **Business rules / alternative flow:** Validasi caller, path, handle dan file identity; tidak memakai shell string; context menu hanya milik aplikasi.
- **UI and integration:** Scan > Custom; picker, invalid path, context action.
- **Acceptance / E01-F03-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Unicode/long path, path invalid, multiple targets, context invocation dan uninstall registration.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E01-F04 — Smart scan (P0)
- **User story:** Sebagai Pengguna, saya membutuhkan Smart scan agar mengubah ui menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan.
- **Baseline acceptance:** Change file or rules; cache invalidated; scan runs again
- **Functional requirement:** Smart Scan menggunakan cache berdasarkan identitas, content fingerprint, engine/rule generation dan policy revision.
- **Business rules / alternative flow:** Cache hanya untuk hasil lengkap; perubahan file atau rules invalidasi; jika identitas tidak pasti lakukan scan ulang.
- **UI and integration:** Scan > Smart; cached vs scanned counters.
- **Acceptance / E01-F04-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Ubah isi file dengan ukuran sama, ganti rule generation; buktikan rescan dan cache hit yang sah.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E01-F05 — Multi-engine verdict (P0)
- **User story:** Sebagai Pengguna, saya membutuhkan Multi-engine verdict agar mengubah ui menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan.
- **Baseline acceptance:** Benign file clean only with all required engines; EICAR and harmless YARA fixture detected; timeout unknown
- **Functional requirement:** Integrasikan ClamAV dan YARA-X sebagai worker terisolasi; agregasi verdict per engine beserta version/coverage.
- **Business rules / alternative flow:** Detected bila engine mendeteksi; Clean hanya jika semua required engine selesai tanpa limit/skip; timeout/error bukan clean.
- **UI and integration:** Engine status, detection details, rule/source and coverage.
- **Acceptance / E01-F05-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Benign clean fixture, deterministic YARA rule, EICAR di VM; engine crash/timeout/oversize; catat jika Defender intercepts.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E01-F06 — Scan control and report (P0)
- **User story:** Sebagai Pengguna, saya membutuhkan Scan control and report agar mengubah ui menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan.
- **Baseline acceptance:** Progress follows actual counters; unknown totals indeterminate; terminal job immutable
- **Functional requirement:** Job control, actual progress, cancellation, history/report, pause/resume hanya jika supported.
- **Business rules / alternative flow:** Terminal immutable; total unknown indeterminate; cancel tidak menghapus hasil parsial; reconnect snapshot + sequence.
- **UI and integration:** Scan detail, progress, report/history.
- **Acceptance / E01-F06-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Close/reopen UI saat scan; cancel saat busy; duplicate request, stale event, restart recovery dan persistence.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E02-F01 — Quarantine (P0)
- **User story:** Sebagai Pengguna/admin, saya membutuhkan Quarantine agar mengubah ui menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan.
- **Baseline acceptance:** Crash between move and DB commit recovered; no executable vault access
- **Functional requirement:** Quarantine sesuai policy dan otorisasi; vault ACL, unique opaque ID, digest, action journal.
- **Business rules / alternative flow:** Revalidate identity sebelum move; no execution; cross-volume copy verify sebelum delete; crash recovery.
- **UI and integration:** Threat details > quarantine; pending/applied/failed.
- **Acceptance / E02-F01-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Disposable detected fixture; crash antara file move dan DB commit; access denied dan identity swap.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E02-F02 — Restore and delete (P0)
- **User story:** Sebagai Pengguna/admin, saya membutuhkan Restore and delete agar mengubah ui menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan.
- **Baseline acceptance:** Restore hash matches; collision does not overwrite silently; unauthorized request denied
- **Functional requirement:** Restore/delete item berdasarkan ID, consent eksplisit, integrity check, safe destination.
- **Business rules / alternative flow:** Tidak overwrite; restore ancaman membutuhkan warning; delete hanya vault item terpilih; journal failure.
- **UI and integration:** Quarantine detail, restore destination, destructive confirmation.
- **Acceptance / E02-F02-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Hash restored cocok, collision tidak overwrite, unauthorized dan corrupted vault ditolak.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E02-F03 — Exclusions (P0)
- **User story:** Sebagai Pengguna/admin, saya membutuhkan Exclusions agar mengubah ui menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan.
- **Baseline acceptance:** Excluded item reported skipped; policy revision conflict rejected
- **Functional requirement:** CRUD exclusion scoped per user/policy, normalized path dan revision; audit perubahan.
- **Business rules / alternative flow:** Exclusion ditampilkan skipped; jangan default exclude lokasi luas; stale revision conflict.
- **UI and integration:** Protection > exclusions; preview, add/remove.
- **Acceptance / E02-F03-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: File excluded terlihat skipped; remove triggers scan; invalid scope dan revision conflict ditolak.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E03-F01 — Signature updates (P0)
- **User story:** Sebagai Pengguna/service, saya membutuhkan Signature updates agar mengubah ui menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan.
- **Baseline acceptance:** Valid generation activates; offline preserves previous generation
- **Functional requirement:** FreshClam official signature update; staged generation, validate, activate and health check.
- **Business rules / alternative flow:** Respect upstream limits; retain last valid generation; update failure/stale status visible.
- **UI and integration:** Updates > definitions; age, progress, retry.
- **Acceptance / E03-F01-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Actual download, activation, network outage, interrupted transfer, engine reload dan offline scan.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E03-F02 — Rule/feed updates (P0)
- **User story:** Sebagai Maintainer/service, saya membutuhkan Rule/feed updates agar mengubah ui menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan.
- **Baseline acceptance:** Invalid signature, downgrade and corrupted bundle rejected
- **Functional requirement:** Verified YARA rule/feed bundles dengan signed manifest, version, compile check dan source provenance.
- **Business rules / alternative flow:** Reject invalid signature, downgrade dan unsupported license; no remote code execution; no user sample uploads.
- **UI and integration:** Updates > rules; source/version/last check.
- **Acceptance / E03-F02-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Valid benign bundle, malformed rule, bad signature, old version, compile failure preserves active rules.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E03-F03 — Application/engine updates (P0)
- **User story:** Sebagai Maintainer/admin, saya membutuhkan Application/engine updates agar mengubah ui menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan.
- **Baseline acceptance:** Interrupted update leaves working generation; failed health check rolls back
- **Functional requirement:** Application dan engine update melalui verified package; stage, activate, health check, rollback compatible version.
- **Business rules / alternative flow:** Separate app updater signature, Authenticode and engine validation; no arbitrary URL; consent/elevation where needed.
- **UI and integration:** Updates > application/engine; restart required, failed, rollback.
- **Acceptance / E03-F03-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Authorized VM test signed test-channel artifact; interruption and failed health; production signing remains S7 gate.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E03-F04 — Offline import (P0)
- **User story:** Sebagai Pengguna/admin, saya membutuhkan Offline import agar mengubah ui menjadi antivirus on-demand lokal dengan hasil nyata dan penyimpanan yang dapat dipulihkan.
- **Baseline acceptance:** Unsigned or incompatible import rejected; definition age visible
- **Functional requirement:** Offline import verified signature/rule bundle from local picker, compatibility and generation check.
- **Business rules / alternative flow:** Reject unsigned/untrusted or downgrade; no archive path escape; age visible even offline.
- **UI and integration:** Updates > offline import; preview, error, actual version.
- **Acceptance / E03-F04-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Valid offline bundle, corrupt/unsigned/incompatible input, path traversal fixture; old generation remains usable.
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
### Backend integration details
- Architecture: unprivileged WebView → narrow Tauri command → authenticated local named pipe → Rust service → bounded restricted worker → ClamAV/YARA-X → SQLite/vault → snapshot/channel. Service sole writer, worker no outbound network; reject remote named pipe clients, derive identity from token; no exposed unauthenticated clamd TCP endpoint. Use verified absolute executable path and argument arrays; no arbitrary command UI.
- Contract proposals (adapt existing names): start_scan(scope, mode, request_id), cancel_scan(job_id), get_scan_snapshot(job_id), list_history(cursor), quarantine(detection_id), restore(item_id, approved_destination), update_check(), update_apply(generation), get_health(). Each result includes typed error, request/operation ID, coverage, generation, timestamp; sensitive actions authorize caller and check idempotency.
- Job states: Queued → Running → Completed/Partial/Failed/Cancelled; pause only if supported. Verdict independent: Detected/Clean/Unknown/Skipped/Error. Counters sum correctly; total unknown uses indeterminate. Channel sequence and snapshot on reconnect.
- DB: scan_job, scan_result, detection, engine_generation, quarantine, exclusion, update_job, event, settings, action_journal, schedule only where needed. Transactions, indexes, FK, retention, migrations and recovery from incomplete journal; no frontend SQL. Keep active generation pinned for each job.
- Windows Service lifecycle and scheduled operation foundation: install in authorized VM, stop/recover, close UI while scan continues, reopen sync. S2 owns continuous watchers and full scheduler. Verify upgrade/uninstall of implemented scope, never delete user data without consent.
- Update trust: verify official FreshClam signatures using upstream supported mechanisms; signed manifests for own bundles; staged generations, atomic pointer swap, compatible rollback, no hidden downgrade; avoid downloading executable from untrusted source. Audit ClamAV GPL obligations and third-party feeds before redistribution.

## 5. Tools, skills, libraries and MCP
| Category | Candidates and use |
|---|---|
| Runtime | windows, windows-service, tokio, serde, thiserror, rusqlite, tracing, yara-x, sha2, reqwest/rustls as needed; ClamAV/FreshClam as verified separate process. |
| CLI/native tooling | ClamAV CLI/daemon after transport ADR; FreshClam, EICAR, Cargo, cargo-nextest, cargo-audit, cargo-deny, cargo-llvm-cov, tauri-driver/Edge WebDriver, Playwright. |
| Skills/MCP | Rust/Tauri skills, Superpowers TDD/debugging, security audit, Ponytail, Context7, Playwright MCP, GitHub MCP scoped; design skill only for changed screens. |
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
| E01-F01 | E01-F01-UAT | P0 | Pending | NOT RUN |
| E01-F02 | E01-F02-UAT | P0 | Pending | NOT RUN |
| E01-F03 | E01-F03-UAT | P0 | Pending | NOT RUN |
| E01-F04 | E01-F04-UAT | P0 | Pending | NOT RUN |
| E01-F05 | E01-F05-UAT | P0 | Pending | NOT RUN |
| E01-F06 | E01-F06-UAT | P0 | Pending | NOT RUN |
| E02-F01 | E02-F01-UAT | P0 | Pending | NOT RUN |
| E02-F02 | E02-F02-UAT | P0 | Pending | NOT RUN |
| E02-F03 | E02-F03-UAT | P0 | Pending | NOT RUN |
| E03-F01 | E03-F01-UAT | P0 | Pending | NOT RUN |
| E03-F02 | E03-F02-UAT | P0 | Pending | NOT RUN |
| E03-F03 | E03-F03-UAT | P0 | Pending | NOT RUN |
| E03-F04 | E03-F04-UAT | P0 | Pending | NOT RUN |

## 10. Acceptance and handoff
**Gate:** Semua 13 P0 memiliki native evidence; E00 lifecycle/installer residual ditutup sesuai scope; production signing tetap S7.

- [ ] Entry dependency verified or blockers recorded.
- [ ] All scoped requirements traced to actual deliverables and evidence.
- [ ] Security, accessibility, architecture and relevant regression reviewed.
- [ ] NFR measurements recorded or explicitly not applicable/blocked.
- [ ] Next numbered revision contains report, tests, risks, handoff and focused commits.
- [ ] PO/security acceptance recorded; no automatic publish or next sprint.

## 11. References
- https://v2.tauri.app/develop/calling-rust/
- https://v2.tauri.app/develop/calling-frontend/
- https://v2.tauri.app/security/capabilities/
- https://docs.clamav.net/manual/Usage/Scanning.html
- https://docs.clamav.net/manual/Usage/SignatureManagement.html
- https://docs.clamav.net/manual/Usage/ClamdProtocol.html
- https://virustotal.github.io/yara-x/docs/api/rust/
- https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights
- https://www.eicar.org/download-anti-malware-testfile/
