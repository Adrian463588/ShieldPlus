# ShieldPlus — Execution Prompt Sprint 00: Project Foundation, Wireframe & Architecture

Act as Principal Architect, Product Manager, Business System Analyst, Senior Rust/Tauri and Windows Endpoint Security Engineer, UI/UX Engineer, QA Lead and DevSecOps Engineer. Continue existing repository; read AGENTS.md and [PRD](PRD_SPRINT_00.md) before editing. Use Revision 02 IDs and latest approved delta.

## Objective and stop condition
Menetapkan baseline produk dan UX, mengurangi risiko teknis sebelum production features. Entry: Repository discovery, reference screenshots, Revision 02; belum memerlukan antivirus produksi. Scope: Editable wireframes seluruh scope, prototype MVP, scaffold Windows, ADR/ERD/IPC, threat model, feasibility evidence. Non-goals: Tidak implementasi production scanner, firewall, native RTP; service/engine spikes hanya untuk kelayakan. Stop at acceptance gate; no automatic next sprint.

## Execution sequence
1. Inspect Git status, actual source, existing docs, tool versions, prior evidence and Windows lab. Preserve user edits. Establish baseline commit and feature-to-UI/backend/test mapping. For S0 audit docs and existing scaffold; for S1 rerun S0 foundation and design gates; for S2 rerun all S1 P0 and relevant E00 gates. Repair blockers first, continue independent work only.
2. Spec Kit baseline/constitution, OpenSpec delta and Superpowers plan/TDD. Assign owners and actual estimates; record business rules, acceptance, ADR and security impact before implementing. Do not duplicate specs.
3. Implement smallest complete slice in dependency order. S0 produces designs, contracts and minimal spikes; S1/S2 connect UI → typed IPC → service → actual engine/OS → persistence → UI. No production mocks. Reuse modules and preserve existing UI.

## Sprint-specific implementation
### Foundation deliverables and analysis
- BSA: stakeholder matrix, AS-IS reference analysis (not assumed installed software), TO-BE journeys, feature inventory and acceptance mapping for all E00–E09. PO approves MVP priorities and outstanding questions; no fictitious velocity or sprint duration.
- UX: map all 42 feature IDs to screen/frame; low-fi for all features, high-fi and clickable MVP paths (onboarding, quick/full/custom scan, result, quarantine, update, service disconnected). Include USB, network, privacy and utilities as future clearly labelled. Create editable FigCraft/Figma or local HTML/SVG with screenshots; ArtCraft only original assets. Record actual tool outputs and licensing. No pixel-copy of commercial UI.
- Architecture: C4 context/container/component/deployment, sequence for scan/update/quarantine, ERD and data dictionary for canonical 12 entities, state machine, typed IPC/error schema, ADR for worker transport, service identity, licensing and update trust. STRIDE threat model includes hostile input, IPC impersonation, update spoofing and path races.
- Feasibility: build shell on Windows; prove minimal typed command/channel, SQLite migration, worker invocation and service startup in isolated spike. Research WFP/WUA/minifilter as later dependencies; no driver installation or disabling protections.
- Handoff: design tokens, exported frames, prototype links or local editable source, architecture decisions, dependency version/licensing matrix, CI scaffold, S1 task backlog and actual build evidence.

### E00-F01 — Install & onboarding
- Implement: Scaffold Tauri dan Rust workspace, onboarding dan installer development; tampilkan kebutuhan WebView2, engine dan izin; lakukan spike instalasi service terbatas.
- Safety / alternative paths: Tidak mengunduh atau memasang komponen tanpa persetujuan; cancel aman; installer tidak mengubah proteksi OS.
- UI: Welcome, setup checklist, dependency missing, cancel, retry.
- Verify: Clean Windows VM: install/uninstall scaffold, cancel onboarding, missing engine dan recovery; final production installer gate S1/S7.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E00-F02 — Health dashboard
- Implement: Buat information architecture, wireframe seluruh scope E00–E09, prototype MVP, dashboard shell dan kontrak health snapshot.
- Safety / alternative paths: Prototype harus berlabel demo; runtime disconnected/unknown bila service belum ada; jangan tampilkan protected palsu.
- UI: Overview, sidebar, scan, protection, network, privacy, utilities, activity, settings; dark/light.
- Verify: Review frame inventory vs RTM; klik critical journeys; simulate disconnected only in test; verify actual runtime unavailable state.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

### E00-F03 — Tray & accessibility
- Implement: Bangun design tokens, reusable accessible components, tray shell dan lifecycle spike service independen.
- Safety / alternative paths: Tray UI tidak menjadi sumber health; close vs exit jelas; reduced motion; service lifecycle production diselesaikan S1/S2.
- UI: Tray, settings, breadcrumbs, skeleton, dialog, focus, error states.
- Verify: Keyboard traversal, contrast, 1024×640, 100/125/150/200% DPI, theme and tray; verify limited service spike or record BLOCKED.
- Save feature-specific evidence and update RTM. If unavailable, report reason and gate; do not fabricate.

## Toolchain
- Libraries: Rust/Tauri v2, React/TypeScript/Vite, existing Tailwind/design tokens; serde, thiserror, windows, rusqlite hanya untuk contract/spike.
- Tools: rustup, Cargo, MSVC Build Tools, Windows SDK, WebView2, Node/package manager existing, Tauri CLI, Mermaid, Figma/FigCraft, ArtCraft, Craft Anything.
- Skills/MCP: Spec Kit, OpenSpec, Superpowers, PM Skills, UI UX Pro Max, Taste/Impeccable/Unslop, Ponytail; Figma/FigCraft MCP, Context7, Playwright, GitHub scoped.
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
- [ ] E00-F01 — Install & onboarding: actual acceptance evidence or explicit blocker.
- [ ] E00-F02 — Health dashboard: actual acceptance evidence or explicit blocker.
- [ ] E00-F03 — Tray & accessibility: actual acceptance evidence or explicit blocker.
- [ ] UI/UX, security, dependency and relevant performance reviews complete.
- [ ] RTM, revision and handoff complete; focused local commits.
- [ ] Gate: E00 production-dependent acceptance dibawa ke S1/S2 dengan status BLOCKED/NOT RUN sampai diuji; foundation gate terpisah dari product feature gate.

Final report per requirement: expected/actual, environment, command/exit code, evidence path, status VERIFIED/FAILED/BLOCKED/NOT RUN, owner, risk and next action. For S0 distinguish foundation deliverable from production acceptance; do not self-approve missing security gates. Merge/push only authorized. Stop at current sprint gate.
