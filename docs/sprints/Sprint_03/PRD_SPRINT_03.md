# ShieldPlus — PRD Sprint 03: Firewall, Network Monitoring & Web Protection

Status: Proposed / NOT RUN | Baseline: Revision 02 | Target: Windows 11 x64 | Owner: PO/BSA (assignment pending)

## 1. Executive overview
ShieldPlus adalah local-first Windows endpoint security suite berbasis Rust/Tauri, gratis bagi pengguna, tanpa VPN, iklan, akun wajib atau cloud backend. Sprint ini melanjutkan Sprint 2 tanpa mengganti frontend atau menurunkan proteksi OS. Tidak ada klaim kesetaraan efektivitas dengan antivirus komersial.

**Problem / value:** Mengendalikan koneksi dan mengurangi paparan domain/URL berbahaya tanpa VPN atau intersepsi TLS.

**Epic:** E05. **Entry dependency:** Windows Firewall tetap aktif; policy Sprint 2, IPC dan scanner stabil.

**Scope & non-goals:** Native firewall policy, network visibility, DNS dan browser extension opsional; tidak membuat kernel callout baru jika API user-mode memadai.

## 2. Business objectives & success measures
- 100% requirement P0 dalam scope memiliki bukti native dan lulus acceptance sebelum sign-off; P1/P2 yang belum tercapai dilaporkan sebagai residual scope, tidak dihapus diam-diam.
- Tidak ada regresi kritis pada Sprint 1–2, tidak ada P0 keamanan/data loss yang terbuka.
- Ukur keberhasilan user journey, coverage, error/recovery, dan resource sesuai NFR; target khusus: Firewall enforcement terbukti pada endpoint nyata, DNS dan extension hanya diklaim sesuai cakupan; tidak ada rule asing yang berubah.
- Stakeholders: pengguna Windows, admin lokal, PO/BSA, Windows/Rust engineer, security reviewer, QA dan maintainer. Hak admin hanya untuk operasi yang memang memerlukan.

## 3. Epic & functional specification
### E05-F01 — Application firewall (P0)
- **User story:** Sebagai Administrator, saya membutuhkan Application firewall agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Controlled endpoint confirms real enforcement; own-rule rollback preserves other rules
- **Functional requirement:** Membuat aturan allow/block per aplikasi, arah, profil, protokol dan port; preview, apply, verify, rollback. Gunakan INetFwPolicy2/INetFwRules atau WFP user-mode dengan ADR memilih satu jalur utama; namespace rule milik ShieldPlus.
- **Business rules / alternative flow:** Draft → Pending → Applied/Failed → RolledBack; effective policy terpisah dari desired policy; GPO dan rule deny eksternal tidak boleh ditimpa.
- **UI & integration:** Network > Firewall; editor rule, preview konflik, confirmation, actual effective status.
- **Acceptance criteria / UAT E05-F01-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Uji endpoint TCP/UDP terkontrol untuk inbound/outbound, IPv4/IPv6, perubahan profil; bandingkan policy sebelum/sesudah; rollback hanya rule milik aplikasi; uji service crash dan uninstall.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E05-F02 — Network monitor (P0)
- **User story:** Sebagai Pengguna, saya membutuhkan Network monitor agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Unknown identity labelled unknown; no packet payload collection by default
- **Functional requirement:** Inventaris koneksi TCP/UDP yang dapat diamati melalui IP Helper API; korelasikan PID dengan waktu pembuatan proses; ETW hanya jika diperlukan.
- **Business rules / alternative flow:** PID reuse atau proses mati → Unknown; tidak mengumpulkan payload atau history browser secara default; UDP tidak dianggap sesi TCP.
- **UI & integration:** Network > Connections; filter, search, detail proses, refresh, timestamps dan coverage.
- **Acceptance criteria / UAT E05-F02-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Bandingkan dengan Get-NetTCPConnection/Get-NetUDPEndpoint pada fixture; uji PID reuse, IPv6, koneksi singkat, akses ditolak, pagination dan overhead.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E05-F03 — DNS protection (P0)
- **User story:** Sebagai Pengguna/admin, saya membutuhkan DNS protection agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Test domain blocked; resolver failure visible; DoH limitations disclosed
- **Functional requirement:** Local DNS policy dengan resolver terverifikasi; normalisasi domain IDNA, aturan subdomain eksplisit, allowlist dan verified feed; pertahankan DNS konfigurasi asli untuk pemulihan.
- **Business rules / alternative flow:** Jangan redirect seluruh jaringan tanpa persetujuan; tampilkan DoH/DoT, VPN eksternal, cache dan alternate resolver sebagai batasan; hindari TLS interception.
- **UI & integration:** Network > Web protection; feed age, coverage, domain exceptions, state degraded.
- **Acceptance criteria / UAT E05-F03-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Domain sintetis blocked/allowed via resolver yang didukung; test IPv4/IPv6, DNS timeout, captive portal, DoH bypass visibility, corrupted feed, reboot dan rollback konfigurasi.
- **Status:** NOT RUN. Owner: backend/Windows engineer + UI engineer; QA verifies; PO/security reviewer accepts.

### E05-F04 — Browser protection (P0)
- **User story:** Sebagai Pengguna, saya membutuhkan Browser protection agar dapat mencapai tujuan epic dengan aman.
- **Baseline acceptance (Revision 02):** Test URL path blocked where supported; extension disconnected state visible; no TLS MITM
- **Functional requirement:** Extension WebExtensions opsional dengan declarativeNetRequest pada browser yang didukung; URL/path dan tracker rules lokal; native messaging hanya bila perlu dengan allowlist origin.
- **Business rules / alternative flow:** Scope browser/profile eksplisit, permission minimal, tidak membaca kredensial, tidak mengirim URL; rule quota dan unsupported browser terlihat.
- **UI & integration:** Web protection > Browser integration; install opt-in, connected/disconnected, reason dan exception.
- **Acceptance criteria / UAT E05-F04-UAT:** Given environment Windows authorized dan dependency siap, when user/service menjalankan workflow, then backend dan UI menghasilkan outcome aktual sesuai berikut: Uji halaman lokal benign URL/path block/allow, rule precedence, disable extension, quota, browser restart, incognito permission; tidak mengklaim seluruh HTTPS traffic terlindungi.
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
| Runtime libraries | windows (Win32_NetworkManagement_WindowsFirewall, IpHelper, WFP sesuai kebutuhan), serde, tokio, rusqlite, idna atau url bila diperlukan; WebExtensions API, TypeScript; reqwest/rustls reuse untuk feed. Jangan tambahkan packet capture library tanpa kebutuhan. |
| Native tools | PowerShell Get-NetFirewallRule/Get-NetTCPConnection/Get-NetUDPEndpoint, netsh wfp untuk diagnosis read-only, pktmon/Wireshark lab metadata saja, browser extension devtools; simplewall dan Portmaster sebagai referensi desain, bukan dependency otomatis. |
| Engineering | Cargo, Rustfmt, Clippy, rust-analyzer, Tauri v2 CLI, TypeScript, existing lockfiles |
| Testing | cargo test/nextest, native Windows automation, tauri-driver, Playwright, benign fixtures |
| Skills | Spec Kit, OpenSpec, Superpowers, Ponytail, Rust/Tauri, security/testing, Anti AI Slop; activate only relevant skills |
| MCP | Context7, Playwright, GitHub, Figma (scoped, optional); local fallback |

Pin exact dependency versions after compatibility check; do not add every candidate. Record installed vs unavailable and license/source in TOOLCHAIN.md.

## 6. Risk register & release gate
Rule lockout / DNS outage → snapshot konfigurasi, rollback tervalidasi dan watchdog; kebocoran riwayat → minimisasi dan retention; konflik GPO → report effective policy dan jangan bypass.

Gate: Firewall enforcement terbukti pada endpoint nyata, DNS dan extension hanya diklaim sesuai cakupan; tidak ada rule asing yang berubah.

## 7. Sprint backlog & sequencing
| Work package | Dependency | Responsible | Exit |
|---|---|---|---|
| A: discovery/regression | previous sprint | BSA/QA | baseline evidence and blockers |
| B: spec/architecture | A | architect/security | delta, ADR, tests and threat review |
| C: E05-F01 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| D: E05-F02 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| E: E05-F03 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
| F: E05-F04 vertical slice | B + feature dependencies | Rust/Windows + UI | native UAT and review |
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
| E05-F01 | P0 | E05-F01-UAT | Controlled endpoint confirms real enforcement; own-rule rollback preserves other rules | Pending | NOT RUN |
| E05-F02 | P0 | E05-F02-UAT | Unknown identity labelled unknown; no packet payload collection by default | Pending | NOT RUN |
| E05-F03 | P0 | E05-F03-UAT | Test domain blocked; resolver failure visible; DoH limitations disclosed | Pending | NOT RUN |
| E05-F04 | P0 | E05-F04-UAT | Test URL path blocked where supported; extension disconnected state visible; no TLS MITM | Pending | NOT RUN |

## 9. Technical references
- https://learn.microsoft.com/en-us/windows/win32/fwp/best-practices
- https://learn.microsoft.com/en-us/windows/win32/fwp/windows-filtering-platform-start-page
- https://learn.microsoft.com/windows/security/operating-system-security/network-security/windows-firewall
- https://developer.chrome.com/docs/extensions/reference/api/declarativeNetRequest
- https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/API/declarativeNetRequest

## 10. Handoff
Read [execution prompt](PROMPT_SPRINT_03.md). Save evidence in next numbered revisions/Revision_NN, not by copying source code. Update canonical baseline only through accepted delta.
