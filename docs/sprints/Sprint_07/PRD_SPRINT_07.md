# ShieldPlus — PRD Sprint 07: Production Hardening, Assurance & Release

Status: Proposed / NOT RUN | Baseline: Revision 02 | Target: Windows 11 x64 | Owner: PO/BSA (assignment pending)

## 1. Executive overview
ShieldPlus adalah local-first Windows endpoint security suite berbasis Rust/Tauri, gratis bagi pengguna, tanpa VPN, iklan, akun wajib atau cloud backend. Sprint ini melanjutkan Sprint 6 tanpa mengganti frontend atau menurunkan proteksi OS. Tidak ada klaim kesetaraan efektivitas dengan antivirus komersial.

**Problem / value:** Menghasilkan kandidat rilis open-source yang auditable, stabil, signed dan jujur tentang cakupan proteksi.

**Epic:** E09. **Entry dependency:** Semua P0 sprint sebelumnya diverifikasi; backlog residual risk disetujui; signing/independent review tersedia atau release dibatasi.

**Scope & non-goals:** Release engineering, end-to-end regression, supply-chain, installer/update recovery, independent assurance; tidak memaksakan standalone claim.

## 2. Business objectives & success measures
- 100% requirement P0 dalam scope memiliki bukti native dan lulus acceptance sebelum sign-off; P1/P2 yang belum tercapai dilaporkan sebagai residual scope, tidak dihapus diam-diam.
- Tidak ada regresi kritis pada Sprint 1–6, tidak ada P0 keamanan/data loss yang terbuka.
- Ukur keberhasilan user journey, coverage, error/recovery, dan resource sesuai NFR; target khusus: Release candidate passes mandatory gates; public publishing only after approval; standalone status remains BLOCKED unless separate assurance gate passes.
- Stakeholders: pengguna Windows, admin lokal, PO/BSA, Windows/Rust engineer, security reviewer, QA dan maintainer. Hak admin hanya untuk operasi yang memang memerlukan.

## 3. Epic & functional specification
### E09-F01 — Activity and notifications (P1)
- **User story:** Sebagai Pengguna/QA, saya membutuhkan Activity and notifications agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Actual events correlated; no promotional popups; pagination works
- **Functional requirement:** Audit activity dan notifications lintas fitur: correlation ID, severity, pagination, retention, actual source, deduplication; redacted export.
- **Business rules / alternative flow:** No promotional popup, no secrets/path exposure lintas user; notification failure tidak menghapus audit.
- **UI & integration:** Activity/Notification center/tray; filter, export, actionable messages.
- **Acceptance criteria / UAT E09-F01-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Trigger real events dari scan/USB/network/utility; pagination, crash/reconnect, retention, access control, notification duplicate.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E09-F02 — Settings and policy (P1)
- **User story:** Sebagai Administrator/pengguna, saya membutuhkan Settings and policy agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Conflict and invalid value handled; defaults documented
- **Functional requirement:** Audit settings dan policy end-to-end: schema version, defaults, validated changes, optimistic concurrency, safe reset dan migration.
- **Business rules / alternative flow:** Admin-only policy enforcement, backend source of truth, no silent protection disable; managed policy wins.
- **UI & integration:** Settings; pending/applied/failed, revision conflict, documented defaults.
- **Acceptance criteria / UAT E09-F02-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Concurrent edits, invalid input, migration, reset, service disconnected, unauthorized update, restart and persistence.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E09-F03 — Supply chain and release (P0)
- **User story:** Sebagai Release engineer, saya membutuhkan Supply chain and release agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Clean VM install/upgrade/uninstall; signatures validated; no orphan own rules
- **Functional requirement:** Pin dependency/CI, SBOM, license notices, signed EXE/MSI, updater artifacts, verified manifest, rollback, clean VM install/upgrade/uninstall, publish plan.
- **Business rules / alternative flow:** Authenticode, updater signature dan driver signing berbeda; private keys isolated; no unsigned public release pretending signed; no automatic publish without authorization.
- **UI & integration:** Onboarding/Update/About; release notes, version, verification failure and recovery.
- **Acceptance criteria / UAT E09-F03-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Fresh install, upgrade from prior supported version, interrupted upgrade, signature tamper, offline, uninstall preserves foreign firewall rules and OS security; verify artifact hashes, provenance, SBOM.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E09-F04 — Independent assurance (P0)
- **User story:** Sebagai Independent security reviewer/QA, saya membutuhkan Independent assurance agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Standalone claim blocked until approved evidence; no test-only parity claim
- **Functional requirement:** Threat model refresh, independent security review, compatibility and detection evaluation; classify release complementary vs standalone based on evidence.
- **Business rules / alternative flow:** EICAR/AMTSO functional checks bukan detection-rate benchmark; no parity claim with commercial AV; standalone requires applicable driver/platform requirements and independent evidence.
- **UI & integration:** Security overview/About; truthful capabilities, limitations, support links.
- **Acceptance criteria / UAT E09-F04-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Native Windows supported builds, Defender coexistence, workload benchmark, benign corpus false positives, independent controlled malware evaluation only by qualified lab; missing gate BLOCKED.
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
| Runtime libraries | Existing Rust/Tauri stack only; cargo-audit, cargo-deny, cargo-nextest, cargo-llvm-cov, cargo-fuzz where justified; CycloneDX or SPDX SBOM tooling; tauri-plugin-updater; avoid new runtime deps for release. |
| Native tools | GitHub Actions Windows runners + isolated Windows VM; SignTool, Tauri signer/updater, MSIX/NSIS/MSI tooling sesuai baseline, Sysinternals, WPR/WPA, tauri-driver/Edge WebDriver, Playwright, dependency audit, SBOM/provenance verification; Driver Verifier/HLK only if driver included. |
| Engineering | Cargo, Rustfmt, Clippy, rust-analyzer, Tauri v2 CLI, TypeScript, existing lockfiles |
| Testing | cargo test/nextest, native Windows automation, tauri-driver, Playwright, benign fixtures |
| Skills | Spec Kit, OpenSpec, Superpowers, Ponytail, Rust/Tauri, security/testing, Anti AI Slop; activate only relevant skills |
| MCP | Context7, Playwright, GitHub, Figma (scoped, optional); local fallback |

Pin exact dependency versions after compatibility check; do not add every candidate. Record installed vs unavailable and license/source in TOOLCHAIN.md.

## 6. Risk register & release gate
Supply-chain compromise → pin, SBOM, least privilege, signing isolation; bad upgrade → staged recovery; missing independent validation/signing → no general availability or standalone claims; review release scope explicitly.

Gate: Release candidate passes mandatory gates; public publishing only after approval; standalone status remains BLOCKED unless separate assurance gate passes.

## 7. Sprint backlog & sequencing
| Work package | Dependency | Responsible | Exit |
|---|---|---|---|
| A: discovery/regression | previous sprint | BSA/QA | baseline evidence and blockers |
| B: spec/architecture | A | architect/security | delta, ADR, tests and threat review |
| C: E09-F01 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| D: E09-F02 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| E: E09-F03 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| F: E09-F04 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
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
| E09-F01 | P1 | E09-F01-UAT | Actual events correlated; no promotional popups; pagination works | Pending | NOT RUN |
| E09-F02 | P1 | E09-F02-UAT | Conflict and invalid value handled; defaults documented | Pending | NOT RUN |
| E09-F03 | P0 | E09-F03-UAT | Clean VM install/upgrade/uninstall; signatures validated; no orphan own rules | Pending | NOT RUN |
| E09-F04 | P0 | E09-F04-UAT | Standalone claim blocked until approved evidence; no test-only parity claim | Pending | NOT RUN |

## 9. Technical references
- https://csrc.nist.gov/pubs/sp/800/218/final
- https://v2.tauri.app/plugin/updater/
- https://v2.tauri.app/distribute/sign/windows/
- https://v2.tauri.app/security/lifecycle/
- https://slsa.dev/
- https://www.eicar.org/download-anti-malware-testfile/
- https://www.amtso.org/security-features-check/
- https://learn.microsoft.com/en-us/windows-hardware/drivers/dashboard/driver-signing-offerings

## 10. Handoff
Read [execution prompt](PROMPT_SPRINT_07.md). Save evidence in next numbered revisions/Revision_NN, not by copying source code. Update canonical baseline only through accepted delta.
