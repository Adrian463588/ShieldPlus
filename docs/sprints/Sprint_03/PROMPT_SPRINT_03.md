# ShieldPlus — Execution Prompt Sprint 03: Firewall, Network Monitoring & Web Protection

Act as Principal Architect, Product Manager, Business System Analyst, Senior Rust/Tauri and Windows Endpoint Security Engineer, UI/UX Engineer, QA Lead and DevSecOps Engineer. Execute the existing ShieldPlus repository, not a new project. Read AGENTS.md and [PRD Sprint 03](PRD_SPRINT_03.md) before any change. Follow canonical Revision 02 feature IDs and the latest accepted repository delta.

## Objective and stop condition
Mengendalikan koneksi dan mengurangi paparan domain/URL berbahaya tanpa VPN atau intersepsi TLS. Preserve all working functionality and frontend. Entry gate: Windows Firewall tetap aktif; policy Sprint 2, IPC dan scanner stabil. Scope: Native firewall policy, network visibility, DNS dan browser extension opsional; tidak membuat kernel callout baru jika API user-mode memadai. Stop at Sprint 3 acceptance; do not proceed automatically to the next sprint or release.

## Execution order
1. Inspect git status, source tree, previous revisions, tool inventory and actual Windows test environment. Map every existing feature and UI control in scope to backend, IPC, persistence, and tests. Record baseline commit and blockers. Rerun Sprint 1–2 P0 regression (ClamAV/YARA-X, scan/updates/quarantine/history, service, USB, scheduler, frontend and other accepted capabilities). Repair blocking defects first; if missing dependencies, mark dependent requirements BLOCKED and continue independent work only.
2. Use Spec Kit baseline + OpenSpec delta + Superpowers planning/TDD. Write feature acceptance tests before code, threat model and ADRs for new privileged operations; assign owners, dependencies and estimates based on actual repo. Coordinate migrations/IPC with one integrator.
3. Implement the following slices one at a time: UI action/event → validated typed IPC → Rust service → native adapter → actual result → persistence/audit → UI snapshot/notification. Reuse existing scanner, policy, update and database modules. No redundant engine or speculative framework.

### Implement E05-F01 — Application firewall
- Backend: Membuat aturan allow/block per aplikasi, arah, profil, protokol dan port; preview, apply, verify, rollback. Gunakan INetFwPolicy2/INetFwRules atau WFP user-mode dengan ADR memilih satu jalur utama; namespace rule milik ShieldPlus.
- Safety and negative paths: Draft → Pending → Applied/Failed → RolledBack; effective policy terpisah dari desired policy; GPO dan rule deny eksternal tidak boleh ditimpa.
- Frontend: Network > Firewall; editor rule, preview konflik, confirmation, actual effective status.
- Prove end-to-end: Uji endpoint TCP/UDP terkontrol untuk inbound/outbound, IPv4/IPv6, perubahan profil; bandingkan policy sebelum/sesudah; rollback hanya rule milik aplikasi; uji service crash dan uninstall.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E05-F02 — Network monitor
- Backend: Inventaris koneksi TCP/UDP yang dapat diamati melalui IP Helper API; korelasikan PID dengan waktu pembuatan proses; ETW hanya jika diperlukan.
- Safety and negative paths: PID reuse atau proses mati → Unknown; tidak mengumpulkan payload atau history browser secara default; UDP tidak dianggap sesi TCP.
- Frontend: Network > Connections; filter, search, detail proses, refresh, timestamps dan coverage.
- Prove end-to-end: Bandingkan dengan Get-NetTCPConnection/Get-NetUDPEndpoint pada fixture; uji PID reuse, IPv6, koneksi singkat, akses ditolak, pagination dan overhead.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E05-F03 — DNS protection
- Backend: Local DNS policy dengan resolver terverifikasi; normalisasi domain IDNA, aturan subdomain eksplisit, allowlist dan verified feed; pertahankan DNS konfigurasi asli untuk pemulihan.
- Safety and negative paths: Jangan redirect seluruh jaringan tanpa persetujuan; tampilkan DoH/DoT, VPN eksternal, cache dan alternate resolver sebagai batasan; hindari TLS interception.
- Frontend: Network > Web protection; feed age, coverage, domain exceptions, state degraded.
- Prove end-to-end: Domain sintetis blocked/allowed via resolver yang didukung; test IPv4/IPv6, DNS timeout, captive portal, DoH bypass visibility, corrupted feed, reboot dan rollback konfigurasi.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

### Implement E05-F04 — Browser protection
- Backend: Extension WebExtensions opsional dengan declarativeNetRequest pada browser yang didukung; URL/path dan tracker rules lokal; native messaging hanya bila perlu dengan allowlist origin.
- Safety and negative paths: Scope browser/profile eksplisit, permission minimal, tidak membaca kredensial, tidak mengirim URL; rule quota dan unsupported browser terlihat.
- Frontend: Web protection > Browser integration; install opt-in, connected/disconnected, reason dan exception.
- Prove end-to-end: Uji halaman lokal benign URL/path block/allow, rule precedence, disable extension, quota, browser restart, incognito permission; tidak mengklaim seluruh HTTPS traffic terlindungi.
- Update requirement-to-evidence mapping; no mock in production. Capture native screenshots, raw logs and actual state. If unsupported, surface status honestly.

## Toolchain specific to this sprint
- Libraries: windows (Win32_NetworkManagement_WindowsFirewall, IpHelper, WFP sesuai kebutuhan), serde, tokio, rusqlite, idna atau url bila diperlukan; WebExtensions API, TypeScript; reqwest/rustls reuse untuk feed. Jangan tambahkan packet capture library tanpa kebutuhan.
- Tools: PowerShell Get-NetFirewallRule/Get-NetTCPConnection/Get-NetUDPEndpoint, netsh wfp untuk diagnosis read-only, pktmon/Wireshark lab metadata saja, browser extension devtools; simplewall dan Portmaster sebagai referensi desain, bukan dependency otomatis.
- Read the PRD references before selecting API or dependency; validate upstream version, license, Windows build, and actual installed skill. No mandatory external paid tool.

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

## Deliverables
Create the next available `revisions/Revision_NN/` (not necessarily number 3). Save OVERVIEW.md, PLAN.md, TOOLCHAIN.md, REGRESSION_AUDIT.md, BACKEND_IMPLEMENTATION.md, FRONTEND_INTEGRATION.md, ARCHITECTURE_DELTA.md, IPC_SCHEMA_DELTA.md, SECURITY_REVIEW.md, PERFORMANCE_REPORT.md, TEST_RESULTS.md, REQUIREMENTS_TRACEABILITY.md, ACCEPTANCE.md, CHANGELOG.md, HANDOFF.md. Use evidence/screenshots, evidence/raw-logs, evidence/test-results, evidence/benchmarks and evidence/diagrams. Include native test environment and commit identifiers; don't create fake files for missing evidence. Canonical production code remains at root; revision snapshots are historical.

## Acceptance checklist
- [ ] Prior sprint P0 regression executed and blocking dependencies resolved or reported.
- [ ] E05-F01: Application firewall — native acceptance evidence recorded.
- [ ] E05-F02: Network monitor — native acceptance evidence recorded.
- [ ] E05-F03: DNS protection — native acceptance evidence recorded.
- [ ] E05-F04: Browser protection — native acceptance evidence recorded.
- [ ] Every in-scope frontend interaction connected to actual backend or explicitly unavailable.
- [ ] Authorization, failure, rollback, restart, offline and performance tests relevant to scope executed.
- [ ] Anti AI Slop, accessibility, architecture, security, dependency and independent review performed as appropriate.
- [ ] RTM, revision evidence, focused commit and handoff completed.
- [ ] Sprint gate: Firewall enforcement terbukti pada endpoint nyata, DNS dan extension hanya diklaim sesuai cakupan; tidak ada rule asing yang berubah.

Final report: feature ID, requirement, expected/actual, test command and exit code, evidence path, status, blockers, residual risk, owner and next step. Never claim VERIFIED from build success alone. Do not self-approve missing security/signing gates. Do not automatically publish or push.
