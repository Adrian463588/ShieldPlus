# ShieldPlus — PRD Sprint 04: Ransomware, Behavioral Detection & Advanced RTP

Status: Proposed / NOT RUN | Baseline: Revision 02 | Target: Windows 11 x64 | Owner: PO/BSA (assignment pending)

## 1. Executive overview
ShieldPlus adalah local-first Windows endpoint security suite berbasis Rust/Tauri, gratis bagi pengguna, tanpa VPN, iklan, akun wajib atau cloud backend. Sprint ini melanjutkan Sprint 3 tanpa mengganti frontend atau menurunkan proteksi OS. Tidak ada klaim kesetaraan efektivitas dengan antivirus komersial.

**Problem / value:** Mendeteksi perilaku mencurigakan dengan bukti dan mengembangkan jalur on-access yang aman.

**Epic:** E06. **Entry dependency:** E01–E05 lolos regression; file identity, quarantine journal, bounded queues dan service recovery sudah berfungsi.

**Scope & non-goals:** Behavioral alert dan remediation terbatas; minifilter adalah jalur gated, bukan syarat memaksa driver unsigned ke host.

## 2. Business objectives & success measures
- 100% requirement P0 dalam scope memiliki bukti native dan lulus acceptance sebelum sign-off; P1/P2 yang belum tercapai dilaporkan sebagai residual scope, tidak dihapus diam-diam.
- Tidak ada regresi kritis pada Sprint 1–3, tidak ada P0 keamanan/data loss yang terbuka.
- Ukur keberhasilan user journey, coverage, error/recovery, dan resource sesuai NFR; target khusus: Behavioral detection terbukti dengan benign fixture; native RTP hanya VERIFIED jika semua gate driver lulus, jika tidak dipisahkan sebagai BLOCKED.
- Stakeholders: pengguna Windows, admin lokal, PO/BSA, Windows/Rust engineer, security reviewer, QA dan maintainer. Hak admin hanya untuk operasi yang memang memerlukan.

## 3. Epic & functional specification
### E06-F01 — Ransomware monitoring (P1)
- **User story:** Sebagai Administrator, saya membutuhkan Ransomware monitoring agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Benign simulator in isolated VM triggers evidence; no blanket process kill
- **Functional requirement:** Korelasi event file dan proses dalam jendela waktu terbatas; indikator burst perubahan/rename, perubahan ekstensi dan pola aktivitas; rule version dan evidence per alert.
- **Business rules / alternative flow:** Heuristik tidak sama dengan malware terkonfirmasi; alert-only default untuk sinyal lemah; jangan akses isi dokumen untuk telemetry.
- **UI & integration:** Protection > Behavior; timeline, confidence, alasan, coverage, policy.
- **Acceptance criteria / UAT E06-F01-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Simulator benign hanya pada direktori disposable: banyak rename/write; bandingkan backup, build, kompresi normal; ukur false alerts, missed events dan alert latency.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E06-F02 — Cryptomining and persistence (P1)
- **User story:** Sebagai Administrator, saya membutuhkan Cryptomining and persistence agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Benign workloads assessed for false positives; heuristic not definite malware
- **Functional requirement:** Gunakan ETW/provider terdokumentasi dan inventory startup untuk indikator persistence serta resource abuse; korelasikan identitas proses, publisher dan konteks.
- **Business rules / alternative flow:** CPU tinggi saja tidak membuktikan mining; jangan kill proses otomatis atau mengubah startup tanpa otorisasi; telemetry gap → Unknown.
- **UI & integration:** Protection > Suspicious activity; evidence, review, dismiss dan audit.
- **Acceptance criteria / UAT E06-F02-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Uji workload CPU tinggi benign, startup fixture, proses singkat/PID reuse, event loss dan reboot; dokumentasikan false positive.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E06-F03 — Native on-access RTP (P2)
- **User story:** Sebagai Windows/security reviewer, saya membutuhkan Native on-access RTP agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Signed production-compatible driver, HVCI, I/O stress, timeout/recovery tests; otherwise BLOCKED
- **Functional requirement:** Spike minifilter Filter Manager berdasarkan sample Microsoft; kontrak keputusan user-mode, timeout, coverage operasi, cache invalidation, kompatibilitas dan recovery. Implementasi enforcement hanya setelah ADR dan gate persetujuan.
- **Business rules / alternative flow:** Signed production-compatible driver, HVCI, Secure Boot tetap aktif; tidak mengklaim semua akses/eksekusi diblokir; kebijakan timeout/fail-open/fail-closed per operasi ditinjau security reviewer agar tidak memicu deadlock atau lockout.
- **UI & integration:** Protection > On-access; capability matrix, monitoring-only vs enforced, failure dan coverage.
- **Acceptance criteria / UAT E06-F03-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Disposable VM snapshot; I/O concurrency, paging/locked file, worker/service crash, timeout, unload, reboot, Driver Verifier dan HLK yang relevan; verifikasi signature dan HVCI; tanpa fasilitas signing status BLOCKED.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E06-F04 — Remediation (P1)
- **User story:** Sebagai Administrator/pengguna, saya membutuhkan Remediation agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Test restore only verified backup; never promise universal ransomware recovery
- **Functional requirement:** Remediation berbasis policy; reuse quarantine; restore hanya dari vault/backup yang tervalidasi; preview dampak dan audit tindakan.
- **Business rules / alternative flow:** Tidak ada blanket process kill, rollback universal atau jaminan decrypt; verifikasi file identity dan hash; consent untuk destructive action.
- **UI & integration:** Threat details > response; review action, confirmation, recovery result.
- **Acceptance criteria / UAT E06-F04-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Uji quarantine fixture, restore collision, interrupted transaction, no backup available, unauthorized action; tidak mengubah file di luar fixture.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

## 4. System analysis & data contracts
```mermaid
flowchart LR
  U[User or system event] --> UI[Tauri UI or service event adapter]
  UI --> P[Authorized typed IPC / policy]
  P --> S[Rust Security Service]
  S --> A[Windows or engine adapter]
  A --> R[Actual result and coverage]
  R --> DB[(SQLite / action journal)]
  DB --> V[Frontend snapshot and audit]
  R --> E[Failure or degraded state]
  E --> V
```
- AS-IS: use repository inspection to identify implemented and missing slices; no assumption that UI implies implementation. TO-BE: service owns policies, operations, results, and audit; UI observes confirmed state.
- Reuse existing `event`, `settings`, `action_journal`, `scan_job`, `detection`, `engine_generation`, `update_job`, `firewall_rule` as applicable. New tables only when query/persistence needs justify them. Add migration and ERD delta before changing schema; preserve older data, foreign keys and indexes; sole service writer. No direct UI DB access.
- IPC proposal: typed feature-specific commands for query/preview/apply/cancel as appropriate; result includes request ID, operation ID, policy revision, timestamp, status, coverage and typed error. Derive caller identity from OS; no trust in UI role/path. Bounded payload, idempotency for retried writes, authorization and safe recovery.
- State transitions: Idle → Pending → Running → Succeeded/Failed/Partial/Cancelled; Unknown/Unsupported/Degraded for capability health. Separate observed/effective state from desired config. No synthetic success.

## 5. Toolchain & implementation candidates
| Category | Candidate / purpose |
|---|---|
| Runtime libraries | windows, tokio, tracing, serde, rusqlite, yara-x reuse; ETW/TDH bindings; WDK dan shim C minimal hanya jika Rust driver toolchain tidak memenuhi kebutuhan; jangan menambah ML tanpa benchmark. |
| Native tools | Windows Performance Recorder/Analyzer, ETW tracerpt, Procmon, WinDbg, WDK, fltmc untuk inspeksi, Driver Verifier dan HLK hanya di VM yang disetujui; Microsoft Scanner/AvScan samples; Sigma rules sebagai kandidat mapping telemetry. |
| Engineering | Cargo, Rustfmt, Clippy, rust-analyzer, Tauri v2 CLI, TypeScript, existing lockfiles |
| Testing | cargo test/nextest, native Windows automation, tauri-driver, Playwright, benign fixtures |
| Skills | Spec Kit, OpenSpec, Superpowers, Ponytail, Rust/Tauri, security/testing, Anti AI Slop; activate only relevant skills |
| MCP | Context7, Playwright, GitHub, Figma (scoped, optional); local fallback |

Pin exact dependency versions after compatibility check; do not add every candidate. Record installed vs unavailable and license/source in TOOLCHAIN.md.

## 6. Risk register & release gate
False positive → alert-only dan benign workload corpus; driver deadlock/BSOD → VM, timeout review, rollback, independent review; signing biaya/akses → explicit BLOCKED, rilis complementary tanpa driver.

Gate: Behavioral detection terbukti dengan benign fixture; native RTP hanya VERIFIED jika semua gate driver lulus, jika tidak dipisahkan sebagai BLOCKED.

## 7. Sprint backlog & sequencing
| Work package | Dependency | Responsible | Exit |
|---|---|---|---|
| A: discovery/regression | previous sprint | BSA/QA | baseline evidence and blockers |
| B: spec/architecture | A | architect/security | delta, ADR, tests and threat review |
| C: E06-F01 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| D: E06-F02 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| E: E06-F03 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| F: E06-F04 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| Integration/regression | feature slices | QA/integrator | actual results and NFR report |
| Acceptance/handoff | integration | PO/security/QA | signed-off scope or explicit blocked status |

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

## 8. RTM / UAT template
| ID | Priority | Test ID | Expected | Actual/evidence | Status |
|---|---|---|---|---|---|
| E06-F01 | P1 | E06-F01-UAT | Benign simulator in isolated VM triggers evidence; no blanket process kill | Pending | NOT RUN |
| E06-F02 | P1 | E06-F02-UAT | Benign workloads assessed for false positives; heuristic not definite malware | Pending | NOT RUN |
| E06-F03 | P2 | E06-F03-UAT | Signed production-compatible driver, HVCI, I/O stress, timeout/recovery tests; otherwise BLOCKED | Pending | NOT RUN |
| E06-F04 | P1 | E06-F04-UAT | Test restore only verified backup; never promise universal ransomware recovery | Pending | NOT RUN |

## 9. Technical references
- https://learn.microsoft.com/en-us/windows/win32/etw/event-tracing-portal
- https://learn.microsoft.com/en-us/samples/microsoft/windows-driver-samples/scanner-file-system-minifilter-driver/
- https://learn.microsoft.com/en-us/windows-hardware/drivers/ifs/about-file-system-filter-drivers
- https://learn.microsoft.com/en-us/windows-hardware/drivers/dashboard/driver-signing-offerings
- https://learn.microsoft.com/en-us/windows-hardware/drivers/driversecurity/implement-hvci-compatible-code
- https://learn.microsoft.com/en-us/windows-hardware/drivers/driversecurity/driver-security-checklist

## 10. Handoff
Read [execution prompt](PROMPT_SPRINT_04.md). Save evidence in next numbered revisions/Revision_NN, not by copying source code. Update canonical baseline only through accepted delta.
