# ShieldPlus — PRD Sprint 00: Project Foundation, Wireframe & Architecture

Status: Proposed / NOT RUN | Baseline: Revision 02 | Windows 11 x64 | Owner: PO/BSA (assignment pending)

## 1. Executive overview
Local-first open-source Windows security suite, Rust/Tauri, no VPN, mandatory cloud, account, ads or subscription. Preserve existing features and Windows security controls.

**Problem/value:** Menetapkan baseline produk dan UX, mengurangi risiko teknis sebelum production features.

**Epic:** E00. **Entry dependency:** Repository discovery, reference screenshots, Revision 02; belum memerlukan antivirus produksi.

**In scope:** Editable wireframes seluruh scope, prototype MVP, scaffold Windows, ADR/ERD/IPC, threat model, feasibility evidence.

**Out of scope:** Tidak implementasi production scanner, firewall, native RTP; service/engine spikes hanya untuk kelayakan.

## 2. Business objectives and stakeholders
PO owns scope and acceptance; BSA owns actor/flow/business rules/RTM; architect owns contracts; Rust/Windows engineers backend; UI engineer design and integration; QA independent verification; security reviewer risk approval; DevSecOps build and packaging. Local user and administrator are distinct actors; elevation only when justified.
- Target 100% in-scope P0 acceptance with evidence; S0 separates foundation acceptance from deferred production features.
- Zero unresolved critical security/data loss defects; no regression in accepted features. Track requirement coverage, failure recovery, usability and performance.
- AS-IS: inspect repository and evidence; never assume completed sprint. TO-BE: Editable wireframes seluruh scope, prototype MVP, scaffold Windows, ADR/ERD/IPC, threat model, feasibility evidence.
- Estimates/owners/dates assigned after discovery; do not fabricate velocity.

## 3. Epic and functional requirements
### E00-F01 — Install & onboarding (P0)
- **User story:** Sebagai Pengguna/admin, saya membutuhkan Install & onboarding agar menetapkan baseline produk dan ux, mengurangi risiko teknis sebelum production features.
- **Baseline acceptance:** Fresh VM install; unavailable engine shown degraded; cancel setup safely
- **Functional requirement:** Scaffold Tauri dan Rust workspace, onboarding dan installer development; tampilkan kebutuhan WebView2, engine dan izin; lakukan spike instalasi service terbatas.
- **Business rules / alternative flow:** Tidak mengunduh atau memasang komponen tanpa persetujuan; cancel aman; installer tidak mengubah proteksi OS.
- **UI and integration:** Welcome, setup checklist, dependency missing, cancel, retry.
- **Acceptance / E00-F01-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Clean Windows VM: install/uninstall scaffold, cancel onboarding, missing engine dan recovery; final production installer gate S1/S7.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E00-F02 — Health dashboard (P0)
- **User story:** Sebagai Pengguna, saya membutuhkan Health dashboard agar menetapkan baseline produk dan ux, mengurangi risiko teknis sebelum production features.
- **Baseline acceptance:** Disconnect service; dashboard becomes Unknown, never green
- **Functional requirement:** Buat information architecture, wireframe seluruh scope E00–E09, prototype MVP, dashboard shell dan kontrak health snapshot.
- **Business rules / alternative flow:** Prototype harus berlabel demo; runtime disconnected/unknown bila service belum ada; jangan tampilkan protected palsu.
- **UI and integration:** Overview, sidebar, scan, protection, network, privacy, utilities, activity, settings; dark/light.
- **Acceptance / E00-F02-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Review frame inventory vs RTM; klik critical journeys; simulate disconnected only in test; verify actual runtime unavailable state.
- **Evidence:** raw command/exit code, actual UI screenshot where applicable, persisted result or design artifact, commit and OS build; NOT RUN.
- **Owner:** relevant engineer; QA verifies; PO/security reviewer accepts.

### E00-F03 — Tray & accessibility (P0)
- **User story:** Sebagai Pengguna keyboard, saya membutuhkan Tray & accessibility agar menetapkan baseline produk dan ux, mengurangi risiko teknis sebelum production features.
- **Baseline acceptance:** Close/reopen UI; service remains active; test 100–200% DPI
- **Functional requirement:** Bangun design tokens, reusable accessible components, tray shell dan lifecycle spike service independen.
- **Business rules / alternative flow:** Tray UI tidak menjadi sumber health; close vs exit jelas; reduced motion; service lifecycle production diselesaikan S1/S2.
- **UI and integration:** Tray, settings, breadcrumbs, skeleton, dialog, focus, error states.
- **Acceptance / E00-F03-UAT:** Given authorized Windows environment and dependencies ready, when workflow is executed, then: Keyboard traversal, contrast, 1024×640, 100/125/150/200% DPI, theme and tray; verify limited service spike or record BLOCKED.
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
### Foundation deliverables and analysis
- BSA: stakeholder matrix, AS-IS reference analysis (not assumed installed software), TO-BE journeys, feature inventory and acceptance mapping for all E00–E09. PO approves MVP priorities and outstanding questions; no fictitious velocity or sprint duration.
- UX: map all 42 feature IDs to screen/frame; low-fi for all features, high-fi and clickable MVP paths (onboarding, quick/full/custom scan, result, quarantine, update, service disconnected). Include USB, network, privacy and utilities as future clearly labelled. Create editable FigCraft/Figma or local HTML/SVG with screenshots; ArtCraft only original assets. Record actual tool outputs and licensing. No pixel-copy of commercial UI.
- Architecture: C4 context/container/component/deployment, sequence for scan/update/quarantine, ERD and data dictionary for canonical 12 entities, state machine, typed IPC/error schema, ADR for worker transport, service identity, licensing and update trust. STRIDE threat model includes hostile input, IPC impersonation, update spoofing and path races.
- Feasibility: build shell on Windows; prove minimal typed command/channel, SQLite migration, worker invocation and service startup in isolated spike. Research WFP/WUA/minifilter as later dependencies; no driver installation or disabling protections.
- Handoff: design tokens, exported frames, prototype links or local editable source, architecture decisions, dependency version/licensing matrix, CI scaffold, S1 task backlog and actual build evidence.

## 5. Tools, skills, libraries and MCP
| Category | Candidates and use |
|---|---|
| Runtime | Rust/Tauri v2, React/TypeScript/Vite, existing Tailwind/design tokens; serde, thiserror, windows, rusqlite hanya untuk contract/spike. |
| CLI/native tooling | rustup, Cargo, MSVC Build Tools, Windows SDK, WebView2, Node/package manager existing, Tauri CLI, Mermaid, Figma/FigCraft, ArtCraft, Craft Anything. |
| Skills/MCP | Spec Kit, OpenSpec, Superpowers, PM Skills, UI UX Pro Max, Taste/Impeccable/Unslop, Ponytail; Figma/FigCraft MCP, Context7, Playwright, GitHub scoped. |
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
| E00-F01 | E00-F01-UAT | P0 | Pending | NOT RUN |
| E00-F02 | E00-F02-UAT | P0 | Pending | NOT RUN |
| E00-F03 | E00-F03-UAT | P0 | Pending | NOT RUN |

## 10. Acceptance and handoff
**Gate:** E00 production-dependent acceptance dibawa ke S1/S2 dengan status BLOCKED/NOT RUN sampai diuji; foundation gate terpisah dari product feature gate.

- [ ] Entry dependency verified or blockers recorded.
- [ ] All scoped requirements traced to actual deliverables and evidence.
- [ ] Security, accessibility, architecture and relevant regression reviewed.
- [ ] NFR measurements recorded or explicitly not applicable/blocked.
- [ ] Next numbered revision contains report, tests, risks, handoff and focused commits.
- [ ] PO/security acceptance recorded; no automatic publish or next sprint.

## 11. References
- https://github.com/github/spec-kit
- https://github.com/Fission-AI/OpenSpec
- https://github.com/obra/superpowers
- https://github.com/storytold/figcraft
- https://github.com/storytold/artcraft
- https://github.com/storytold/craft-anything
- https://developers.figma.com/docs/figma-mcp-server/
- https://v2.tauri.app/security/capabilities/
