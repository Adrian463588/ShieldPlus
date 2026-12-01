# PRD Sprint 08 — Ollama runtime & model integration

Status: Proposed | 1 December 2026 | Owner: TBD (PO/BSA) | Epic E10 | Windows 11 x64

## Objective
Pengguna dapat menggunakan model existing tanpa download ulang atau login wajib.

## Requirements and acceptance
| ID | Priority | Requirement | Acceptance / observable outcome |
|---|---|---|---|
| E10-F01 | P0 | Discovery | API sehat -> daftar model aktual; API mati tetapi aplikasi terpasang -> tombol Buka Ollama/Retry; tidak terpasang -> tautan installer resmi, kembali dan deteksi ulang. |
| E10-F02 | P0 | Model picker | GET /api/tags; tampilkan tag, size, quantization bila tersedia; refresh; model custom dan OLLAMA_MODELS non-default tetap terdeteksi. Jangan membaca blob langsung. |
| E10-F03 | P0 | Local chat | Model dipilih -> POST /api/chat streaming NDJSON; cancel, timeout, malformed response, empty list, model hilang, restart ditangani. |
| E10-F04 | P1 | Download opt-in | Katalog resmi, pilih tag, cek ruang disk dengan margin, konfirmasi ukuran; POST /api/pull atau CLI typed bila diperlukan; progress aktual, retry/cancel; tidak download otomatis. |
| E10-F05 | P1 | Cloud opt-in | Tampilkan Local vs Cloud; sign-in resmi via Ollama CLI/app bila diperlukan; probe akses model dengan pesan benign; 401/403/429/offline jelas; tidak menganggap semua cloud model milik akun. |
| E10-F06 | P0 | Compatibility/resource | Uji tools/JSON per tag dan versi; model unsupported tetap chat-only atau action picker; batasi concurrency, context, output, timeout dan keep_alive; protection punya prioritas. |

### Flow / arsitektur
Unprivileged Tauri Rust Ollama adapter -> localhost:11434 -> Ollama user session. Service keamanan tidak memanggil model dan tidak membaca akun user. Fixed loopback endpoint, deny redirects/proxy eksternal, timeouts, response size bounds; local API tidak punya auth, bukan trust boundary. Jangan bind 0.0.0.0. Cek GET /api/version, /api/tags, /api/ps; POST /api/show sesuai versi (verifikasi docs/API), /api/chat dan /api/pull. Bedakan runtime absent/stopped/unreachable; jangan menyimpulkan uninstall hanya dari port mati. Discovery installer melalui path/registry resmi tanpa menjalankan binary tidak tepercaya; gunakan tautan https://ollama.com/download/windows dan user menjalankan installer. Jangan bundling Ollama atau membaca token/private key. Local mode tidak butuh akun. Cloud default off; gunakan sesi Ollama existing dan alur `ollama signin` yang didokumentasikan, jangan membuat login form sendiri. Daftar cloud model dari katalog resmi, status entitlement unknown sampai probe; tidak ada fallback diam-diam, biaya/kuota dapat berlaku. Cloud hanya percakapan umum yang tidak mengandung data keamanan/identitas lokal; tidak mengaktifkan eksekusi aksi dari cloud pada MVP.

Gemma candidates: `gemma4:e2b`, `gemma4:e4b`, tag IT/quantized aktual dari API. Jangan hardcode hanya dua model. Gunakan model existing prioritas; rekomendasi e2b untuk mesin terbatas setelah benchmark, bukan janji fit VRAM. Context awal 2048–4096, satu request aktif, target latency diukur per perangkat; jangan unload model user lain tanpa izin. Ollama cloud tidak mendukung structured outputs menurut docs saat riset. UI Settings > Assistant: status, refresh, picker, setup, optional download, disable; tanpa mandatory onboarding.

### Test / target
Windows VM/host berizin: absent, stopped, installed empty, installed 2+ models, custom model dir, offline local chat, cloud consent/auth/limit, slow stream/cancel, malformed payload, disk low, model deleted, app restart. Catat time-to-first-token, tokens/s, RAM/VRAM, CPU, scan throughput bersamaan. Target usulan: satu request aktif; tidak menghambat UI/protection; budget tambahan diukur terpisah dari baseline S0. No cloud egress in local mode (verify capture).

## Tools / skills
reqwest/rustls (reuse), serde, tokio, tracing; Ollama API/CLI resmi; Context7 untuk docs; Superpowers, Karpathy, Ponytail; native Windows test.

## Delivery plan
1. Inventory and dependency readiness, gap/risks, approve spec delta.
2. Implement smallest end-to-end slice behind existing capability checks; tests first for deterministic policy.
3. Complete remaining approved requirements, negative and regression tests, UX review.
4. Native Windows evidence, security review, rollback and handoff.

## Owners / dependencies
PO/BSA accepts scope; service/Windows engineer owns IPC and native operations; UI engineer owns interaction; QA/security independently verifies. Entry depends on applicable earlier verified requirements, not simply sprint number.

## Governance, definition of ready/done (berlaku setiap sprint)
- Baca AGENTS.md, PRD.md, ARCHITECTURE.md, IPC_CONTRACT.md, DATA_SCHEMA.md, DESIGN.md, SECURITY.md, THREAT_MODEL.md, TEST_PLAN.md, REQUIREMENTS_TRACEABILITY.md, AGENT_TOOLCHAIN.md dan evidence sprint sebelumnya. Audit source/build aktual; dokumen bukan bukti implementasi. Baseline commit dan pemilik dicatat; estimasi setelah discovery.
- Spec Kit untuk baseline/constitution; OpenSpec untuk proposal, design, spec delta, tasks dan validasi; Superpowers untuk plan, worktree, TDD, debugging, review dan verification. Jangan membuat tiga spesifikasi yang saling bertentangan. Ikuti REVISION_WORKFLOW; gunakan Revision_NN berikutnya yang tersedia.
- Pertahankan Rust/Tauri v2/React TS, service Windows berotorisasi, SQLite service sole writer, worker terbatas, ClamAV/YARA-X. KISS/YAGNI, DRY, SOLID, clean code; tidak menambah framework tanpa ADR. Tidak ada shell/SQL generik, tidak menonaktifkan Defender, tidak mengirim sampel/rahasia/path ke cloud. Tidak ada dummy production, tombol palsu atau hasil simulasi yang disebut aktual.
- Entry: kontrak dan dependency terkait stabil; bila belum, perbaiki atau tandai BLOCKED dan lanjut hanya slice independen. Exit: seluruh P0 yang applicable punya bukti Windows aktual, review independen, regresi, dokumentasi, rollback, dan sign-off PO/security. Semua status awal NOT RUN. Tidak ada auto publish/push; commit lokal setelah review. Tidak ada klaim standalone tanpa G10.
- Evidence: requirement -> task -> code -> test -> evidence -> status; catat commit, OS/build, hardware, model tag/digest, versi tools, waktu, exit code, expected/actual, log tersanitasi dan screenshot bila relevan. Status VERIFIED hanya untuk bukti nyata; FAILED/BLOCKED/NOT RUN tetap eksplisit. Fixture benign/EICAR di VM berizin, jangan unduh malware. Linux CI bukan bukti Windows.
- Toolchain: gunakan registry TOOLCHAIN_RESEARCH.md dan existing AGENT_TOOLCHAIN; pin commit/version dan license; inspect SKILL.md, permissions, smoke test. Jangan jalankan installer/script upstream tak ditinjau. Skills/MCP development-only, bukan runtime dependency.

## Checklist
- [ ] Actual inventory and spec delta approved
- [ ] Applicable P0 and agreed P1 implemented or explicitly blocked
- [ ] Native Windows positive/negative evidence and regression
- [ ] Security/privacy, UX and performance gates
- [ ] RTM, revision, rollback and handoff updated
