# ShieldPlus — PRD Sprint 05: Privacy, Vulnerability & Advanced Security

Status: Proposed / NOT RUN | Baseline: Revision 02 | Target: Windows 11 x64 | Owner: PO/BSA (assignment pending)

## 1. Executive overview
ShieldPlus adalah local-first Windows endpoint security suite berbasis Rust/Tauri, gratis bagi pengguna, tanpa VPN, iklan, akun wajib atau cloud backend. Sprint ini melanjutkan Sprint 4 tanpa mengganti frontend atau menurunkan proteksi OS. Tidak ada klaim kesetaraan efektivitas dengan antivirus komersial.

**Problem / value:** Memberikan visibility privasi dan posture keamanan berbasis bukti, bukan klaim universal.

**Epic:** E07. **Entry dependency:** E05 DNS/browser dan E06 telemetry memiliki status capability yang jelas; signed feed pipeline tersedia.

**Scope & non-goals:** Privacy inventory, local parental rules, vulnerability assessment; advanced memory/rootkit/exploit hanya supported assessment atau gated research.

## 2. Business objectives & success measures
- 100% requirement P0 dalam scope memiliki bukti native dan lulus acceptance sebelum sign-off; P1/P2 yang belum tercapai dilaporkan sebagai residual scope, tidak dihapus diam-diam.
- Tidak ada regresi kritis pada Sprint 1–4, tidak ada P0 keamanan/data loss yang terbuka.
- Ukur keberhasilan user journey, coverage, error/recovery, dan resource sesuai NFR; target khusus: Privacy dan vulnerability findings memiliki bukti/coverage; unsupported advanced features tidak aktif dan tidak diklaim.
- Stakeholders: pengguna Windows, admin lokal, PO/BSA, Windows/Rust engineer, security reviewer, QA dan maintainer. Hak admin hanya untuk operasi yang memang memerlukan.

## 3. Epic & functional specification
### E07-F01 — Camera/mic privacy (P1)
- **User story:** Sebagai Pengguna, saya membutuhkan Camera/mic privacy agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Known access visible; unavailable data marked unknown
- **Functional requirement:** Tampilkan status permission dan aktivitas kamera/mikrofon dari API/telemetry yang didokumentasikan pada build Windows target; deep link ke Settings jika kontrol langsung tidak tersedia.
- **Business rules / alternative flow:** Tidak merekam audio/video; tidak mengandalkan registry internal sebagai kontrak resmi; unsupported atau unknown ditampilkan, bukan inactive.
- **UI & integration:** Privacy > Camera/Microphone; source, time, coverage, link settings.
- **Acceptance criteria / UAT E07-F01-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Uji aplikasi benign dengan consent kamera/mikrofon, permission denial, OS build berbeda dan unavailable telemetry; verifikasi tidak ada capture payload.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E07-F02 — Local parental filtering (P1)
- **User story:** Sebagai Administrator, saya membutuhkan Local parental filtering agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Test blocklist applies; no remote tracking or unsupported app-wide claims
- **Functional requirement:** Local parental domain/category filtering memakai policy engine Sprint 3; jadwal opsional jika baseline mendukung, exceptions dan admin authorization.
- **Business rules / alternative flow:** Tidak ada remote tracking, penyimpanan isi browsing atau klaim tamper-proof; tampilkan batasan DoH/browser/profile.
- **UI & integration:** Privacy > Family filtering; policy editor, categories, scope, exceptions.
- **Acceptance criteria / UAT E07-F02-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Uji domain sintetis blocked/allowed, unauthorized policy edit, restart, clock change jika ada jadwal, bypass coverage.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E07-F03 — Secure browsing and antispam (P2)
- **User story:** Sebagai Pengguna, saya membutuhkan Secure browsing and antispam agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Unsupported integrations clearly labelled; no banking-browser parity claim
- **Functional requirement:** Secure browsing guidance dan anti-tracker reuse extension; feasibility antispam hanya pada integration yang jelas dan consent.
- **Business rules / alternative flow:** Tidak membangun banking browser palsu; tidak mengakses email/kredensial atau intercept TLS; antispam unavailable bila belum tervalidasi.
- **UI & integration:** Privacy > Secure browsing; supported browsers, recommendations, availability.
- **Acceptance criteria / UAT E07-F03-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Uji tracker fixture, extension absent, permission denied; review guidance dan privacy; jika spike email tidak tersedia catat BLOCKED/NOT RUN.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E07-F04 — Vulnerability inventory (P1)
- **User story:** Sebagai Pengguna/admin, saya membutuhkan Vulnerability inventory agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Known test inventory matched; stale feed or unknown version visible
- **Functional requirement:** Inventaris OS build, patch, aplikasi dan versi melalui documented interfaces; cocokkan advisory vendor/NVD dengan identifier/version range, confidence dan feed freshness; prioritaskan patch guidance.
- **Business rules / alternative flow:** CPE/name fuzzy match bukan bukti kerentanan; unknown version tidak dianggap aman; jangan eksploitasi target; tidak upload inventory.
- **UI & integration:** Vulnerability > findings; severity, evidence, confidence, source, remediation link.
- **Acceptance criteria / UAT E07-F04-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Fixture versi vulnerable/fixed/unknown, vendor advisory override, stale feed, corrupted update, offline mode, duplicate apps dan policy denied.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E07-F05 — Memory/rootkit/exploit assessment (P2)
- **User story:** Sebagai Security reviewer, saya membutuhkan Memory/rootkit/exploit assessment agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** No feature enabled until capability, authorization and independent validation documented
- **Functional requirement:** Mulai dari audit supported OS mitigations, Secure Boot/HVCI/Defender health dan exploit protection configuration; memory/rootkit inspection feasibility dengan supported read-only API dan scope authorized.
- **Business rules / alternative flow:** Tidak dump memori proses sensitif, tidak bypass protected process atau kernel access; tidak mengklaim rootkit absence; tidak menonaktifkan mitigasi.
- **UI & integration:** Protection > Advanced assessment; observed settings, unsupported, limitations.
- **Acceptance criteria / UAT E07-F05-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Test posture known on/off menggunakan lab konfigurasi yang sudah tersedia, access denied, unsupported capability; independent validation sebelum advanced feature enabled.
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
| Runtime libraries | windows bindings, serde, rusqlite, reqwest/rustls, url; version parsing vendor-specific (semver hanya untuk software yang memakainya); reuse browser extension; optional osquery sebagai benchmark referensi, bukan wajib. |
| Native tools | Windows Settings, Get-ComputerInfo/Get-HotFix sebagai cross-check bukan inventaris lengkap, PowerShell Get-ProcessMitigation, Windows Security UI, browser devtools, NVD API dan Microsoft Security Update Guide; local fixture advisory. |
| Engineering | Cargo, Rustfmt, Clippy, rust-analyzer, Tauri v2 CLI, TypeScript, existing lockfiles |
| Testing | cargo test/nextest, native Windows automation, tauri-driver, Playwright, benign fixtures |
| Skills | Spec Kit, OpenSpec, Superpowers, Ponytail, Rust/Tauri, security/testing, Anti AI Slop; activate only relevant skills |
| MCP | Context7, Playwright, GitHub, Figma (scoped, optional); local fallback |

Pin exact dependency versions after compatibility check; do not add every candidate. Record installed vs unavailable and license/source in TOOLCHAIN.md.

## 6. Risk register & release gate
Privacy leakage → metadata minimal dan local-only; wrong CVE match → confidence dan vendor validation; privileged memory access → deny by default dan advanced gate.

Gate: Privacy dan vulnerability findings memiliki bukti/coverage; unsupported advanced features tidak aktif dan tidak diklaim.

## 7. Sprint backlog & sequencing
| Work package | Dependency | Responsible | Exit |
|---|---|---|---|
| A: discovery/regression | previous sprint | BSA/QA | baseline evidence and blockers |
| B: spec/architecture | A | architect/security | delta, ADR, tests and threat review |
| C: E07-F01 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| D: E07-F02 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| E: E07-F03 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| F: E07-F04 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| G: E07-F05 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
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
| E07-F01 | P1 | E07-F01-UAT | Known access visible; unavailable data marked unknown | Pending | NOT RUN |
| E07-F02 | P1 | E07-F02-UAT | Test blocklist applies; no remote tracking or unsupported app-wide claims | Pending | NOT RUN |
| E07-F03 | P2 | E07-F03-UAT | Unsupported integrations clearly labelled; no banking-browser parity claim | Pending | NOT RUN |
| E07-F04 | P1 | E07-F04-UAT | Known test inventory matched; stale feed or unknown version visible | Pending | NOT RUN |
| E07-F05 | P2 | E07-F05-UAT | No feature enabled until capability, authorization and independent validation documented | Pending | NOT RUN |

## 9. Technical references
- https://learn.microsoft.com/en-us/windows/client-management/manage-desktop-app-privacy-access
- https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/app-capability-declarations
- https://www.nist.gov/itl/nvd
- https://nvd.nist.gov/developers/vulnerabilities
- https://msrc.microsoft.com/update-guide
- https://learn.microsoft.com/en-us/defender-endpoint/exploit-protection

## 10. Handoff
Read [execution prompt](PROMPT_SPRINT_05.md). Save evidence in next numbered revisions/Revision_NN, not by copying source code. Update canonical baseline only through accepted delta.
