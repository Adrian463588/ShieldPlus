# ShieldPlus — PRD Sprint 06: System Optimizer, Shredder, Windows & Driver Update

Status: Proposed / NOT RUN | Baseline: Revision 02 | Target: Windows 11 x64 | Owner: PO/BSA (assignment pending)

## 1. Executive overview
ShieldPlus adalah local-first Windows endpoint security suite berbasis Rust/Tauri, gratis bagi pengguna, tanpa VPN, iklan, akun wajib atau cloud backend. Sprint ini melanjutkan Sprint 5 tanpa mengganti frontend atau menurunkan proteksi OS. Tidak ada klaim kesetaraan efektivitas dengan antivirus komersial.

**Problem / value:** Memelihara sistem dengan tindakan yang dapat dipahami, aman, dan terukur.

**Epic:** E08. **Entry dependency:** Service authorization, action journal, update verification dan UI confirmation pattern stabil.

**Scope & non-goals:** Cleanup allowlist, storage/startup, file shredder terbatas, WUA; tidak ada registry cleaner, RAM booster, BIOS flashing atau driver mirror.

## 2. Business objectives & success measures
- 100% requirement P0 dalam scope memiliki bukti native dan lulus acceptance sebelum sign-off; P1/P2 yang belum tercapai dilaporkan sebagai residual scope, tidak dihapus diam-diam.
- Tidak ada regresi kritis pada Sprint 1–5, tidak ada P0 keamanan/data loss yang terbuka.
- Ukur keberhasilan user journey, coverage, error/recovery, dan resource sesuai NFR; target khusus: Maintenance actions terbukti aman pada fixtures; WUA/driver real installation hanya VERIFIED bila benar-benar diuji.
- Stakeholders: pengguna Windows, admin lokal, PO/BSA, Windows/Rust engineer, security reviewer, QA dan maintainer. Hak admin hanya untuk operasi yang memang memerlukan.

## 3. Epic & functional specification
### E08-F01 — Optimizer (P1)
- **User story:** Sebagai Pengguna/admin, saya membutuhkan Optimizer agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Locked/protected files skipped; changed identity invalidates preview; no registry cleaner
- **Functional requirement:** Scan allowlisted temporary files, preview path/size/reason; pilih item, revalidate identity dan consent sebelum delete; catat actual freed bytes.
- **Business rules / alternative flow:** Protected paths, reparse points, locked files dan changed identity ditolak/skip; tidak bersihkan quarantine, browser credentials, Windows component store atau user documents otomatis.
- **UI & integration:** Utilities > Optimizer; review list, selected size, confirmation, actual summary.
- **Acceptance criteria / UAT E08-F01-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Uji fixture temp, junction menuju protected path, file berubah setelah preview, access denied, partial failure; actual bytes tidak disamakan dengan estimate.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E08-F02 — Storage and startup (P1)
- **User story:** Sebagai Pengguna/admin, saya membutuhkan Storage and startup agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Actual sizes shown; startup change reversible where supported
- **Functional requirement:** Storage analysis read-only dengan traversal bounded; inventory startup via supported interfaces; enable/disable hanya pada scope yang dapat dipulihkan.
- **Business rules / alternative flow:** Jangan ubah boot/system services atau security startup; ukuran logical vs allocated dijelaskan; undo jika supported.
- **UI & integration:** Utilities > Storage/Startup; breakdown, source, impact, undo.
- **Acceptance criteria / UAT E08-F02-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Fixture nested dirs, sparse/hardlink, access denied; reversible startup fixture dan restart; unauthorized change ditolak.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E08-F03 — File shredder (P1)
- **User story:** Sebagai Pengguna, saya membutuhkan File shredder agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** HDD best-effort verified on disposable fixture; SSD no erasure guarantee
- **Functional requirement:** Best-effort shred file milik pengguna pada HDD yang teridentifikasi, preview irreversible, explicit confirmation, revalidate identity dan protected path deny.
- **Business rules / alternative flow:** SSD/TRIM/wear leveling, snapshots, COW, backup dan hardlinks membuat jaminan erasure tidak valid; SSD/unknown media tampilkan keterbatasan dan opsi delete biasa, tanpa klaim sanitization.
- **UI & integration:** Utilities > Shredder; media type, warnings, irreversible consent, outcome.
- **Acceptance criteria / UAT E08-F03-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Disposable HDD/virtual test fixture untuk logical behavior (bukan bukti physical erase); test junction, hardlinks, locked file, cancellation/partial overwrite, SSD/unknown refusal policy.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E08-F04 — Windows Update (P1)
- **User story:** Sebagai Administrator, saya membutuhkan Windows Update agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Actual WUA results; policy denied/reboot pending handled; no forced restart
- **Functional requirement:** WUA COM discovery, applicable updates, metadata, download/install dengan explicit consent dan policy respect; tampilkan reboot pending dan hasil per update.
- **Business rules / alternative flow:** Jangan bypass WSUS/GPO, force restart, disable Windows Update orchestrator atau menjanjikan rollback semua update; defer saat konflik active servicing.
- **UI & integration:** Utilities > Windows Update; source, KB, size, selection, stage, reboot prompt.
- **Acceptance criteria / UAT E08-F04-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Authorized VM: actual WUA query, applicable update install jika tersedia, offline, no updates, policy denied, per-item failure, reboot pending; jika tidak ada update install NOT RUN.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E08-F05 — Driver inventory and update (P1)
- **User story:** Sebagai Administrator, saya membutuhkan Driver inventory and update agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Publisher/version shown; signed applicable package only; failure and reboot state reported
- **Functional requirement:** SetupAPI/Configuration Manager inventory, device instance, current provider/version; WUA applicable driver offers; install hanya signed applicable packages setelah consent.
- **Business rules / alternative flow:** Tidak gunakan third-party driver sites, force downgrade/BIOS/firmware, atau menganggap versi terbaru selalu cocok; rollback hanya jika Windows mendukung.
- **UI & integration:** Utilities > Driver update; device details, current/offered version, publisher, risk, result.
- **Acceptance criteria / UAT E08-F05-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: VM atau authorized spare device: inventory vs Device Manager, no driver available, signed applicability, wrong package denied, failed install and reboot; real install jika tersedia.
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
| Runtime libraries | windows bindings untuk WUA COM, SetupAPI, Configuration Manager, filesystem dan volume; tokio blocking worker untuk COM dengan apartment lifecycle yang benar; rusqlite/action journal, serde; tidak perlu optimizer framework baru. |
| Native tools | PowerShell, Device Manager, Windows Update Settings, pnputil untuk inventory/cross-check, Process Monitor di lab, Sysinternals Disk Usage/SDelete hanya referensi; VM snapshots dan disposable test volumes. |
| Engineering | Cargo, Rustfmt, Clippy, rust-analyzer, Tauri v2 CLI, TypeScript, existing lockfiles |
| Testing | cargo test/nextest, native Windows automation, tauri-driver, Playwright, benign fixtures |
| Skills | Spec Kit, OpenSpec, Superpowers, Ponytail, Rust/Tauri, security/testing, Anti AI Slop; activate only relevant skills |
| MCP | Context7, Playwright, GitHub, Figma (scoped, optional); local fallback |

Pin exact dependency versions after compatibility check; do not add every candidate. Record installed vs unavailable and license/source in TOOLCHAIN.md.

## 6. Risk register & release gate
Data loss → allowlist, preview, identity recheck, consent; driver/OS regression → official applicability, maintenance window, supported recovery; SSD false assurance → no erasure guarantee.

Gate: Maintenance actions terbukti aman pada fixtures; WUA/driver real installation hanya VERIFIED bila benar-benar diuji.

## 7. Sprint backlog & sequencing
| Work package | Dependency | Responsible | Exit |
|---|---|---|---|
| A: discovery/regression | previous sprint | BSA/QA | baseline evidence and blockers |
| B: spec/architecture | A | architect/security | delta, ADR, tests and threat review |
| C: E08-F01 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| D: E08-F02 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| E: E08-F03 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| F: E08-F04 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| G: E08-F05 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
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
| E08-F01 | P1 | E08-F01-UAT | Locked/protected files skipped; changed identity invalidates preview; no registry cleaner | Pending | NOT RUN |
| E08-F02 | P1 | E08-F02-UAT | Actual sizes shown; startup change reversible where supported | Pending | NOT RUN |
| E08-F03 | P1 | E08-F03-UAT | HDD best-effort verified on disposable fixture; SSD no erasure guarantee | Pending | NOT RUN |
| E08-F04 | P1 | E08-F04-UAT | Actual WUA results; policy denied/reboot pending handled; no forced restart | Pending | NOT RUN |
| E08-F05 | P1 | E08-F05-UAT | Publisher/version shown; signed applicable package only; failure and reboot state reported | Pending | NOT RUN |

## 9. Technical references
- https://learn.microsoft.com/en-us/windows/desktop/Wua_Sdk/portal-client
- https://learn.microsoft.com/en-us/windows/win32/wua_sdk/using-the-windows-update-agent-api
- https://learn.microsoft.com/windows-hardware/drivers/install/setupapi
- https://learn.microsoft.com/en-us/windows-hardware/drivers/devtest/pnputil
- https://csrc.nist.gov/pubs/sp/800/88/r2/final

## 10. Handoff
Read [execution prompt](PROMPT_SPRINT_06.md). Save evidence in next numbered revisions/Revision_NN, not by copying source code. Update canonical baseline only through accepted delta.
