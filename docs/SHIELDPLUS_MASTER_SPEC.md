# Shield Plus — Master Product & Feature Specification

**Versi:** 1.0 | **Tanggal:** 30 November 2026 | **Status:** Draft requirement, belum implementasi

**Authority:** Supplemental concept catalog only. `docs/PRD.md` and approved OpenSpec deltas are the canonical product requirements. AI/Ollama and voice-command proposals in this document remain optional research scope (P3) until separately reviewed; conflicts in IDs, priorities, or sprint assignment do not override the PRD.

## 1. Visi dan batasan

Security suite Windows 11 x64 gratis, local-first, Rust-first, Tauri v2, alternatif fungsional Bitdefender/ESET/Avira/Avast dan sebagian CCleaner. Tidak ada VPN, iklan, subscription, akun wajib, telemetry wajib, atau cloud backend wajib. Pemindaian dan AI berjalan lokal; internet hanya diperlukan untuk pembaruan yang diizinkan. Pertahankan Microsoft Defender dan Windows Security sebagai proteksi utama sampai kemampuan standalone benar-benar tervalidasi. Feature parity bukan bukti kesetaraan deteksi.

Dokumen ini menggabungkan dua rancangan dalam referensi pengguna dan memperluasnya dengan AI Agent serta voice command. Semua requirement berstatus Planned; tidak ada klaim hasil pengujian. P0 = fondasi wajib, P1 = perluasan utama, P2 = advanced dengan release gate, P3 = opsional setelah evaluasi.

## 2. Sitemap dan katalog requirement

Setiap ID berikut merupakan requirement yang harus dipetakan ke screen, backend nyata, test case dan evidence. Tidak boleh ada menu kosong atau tombol palsu; fitur yang belum didukung diberi label transparan dan alasan.

| ID | Menu / fitur | Requirement dan hasil yang diharapkan | Prioritas |
|---|---|---|---|
| OV-01 | Overview / Security dashboard | Status engine, service, firewall, monitoring, usia database, status Defender dan last scan dari sumber aktual | P0 |
| OV-02 | Security health check | Ringkasan masalah, rekomendasi remediasi dan navigasi ke pengaturan terkait | P0 |
| OV-03 | Quick actions | Quick/full/custom scan, update, AI Agent, progress job aktif | P0 |
| SC-01 | Scan / Quick scan | Lokasi berisiko, startup, temporary, Downloads; tampilkan cakupan | P0 |
| SC-02 | Full system scan | Semua volume lokal yang dipilih dan dapat diakses; laporkan skipped/locked/error | P0 |
| SC-03 | Custom scan | File, folder atau drive melalui picker; multi-target | P0 |
| SC-04 | Smart scan | Incremental scan dengan cache tervalidasi dan invalidasi saat definisi berubah | P1 |
| SC-05 | USB / External drive scan | Deteksi volume baru, auto/manual scan, eject handling; tanpa auto-execute | P1 |
| SC-06 | Scheduled scan | Jadwal, missed job policy, timezone, battery policy, edit/delete | P1 |
| SC-07 | Explorer context menu | Scan with Shield Plus untuk file/folder terpilih | P1 |
| SC-08 | Scan controls | Queue, progress aktual, pause/resume/cancel jika engine mendukung, elapsed time, report | P0 |
| SC-09 | Engine settings | ClamAV, YARA-X, hash matching, archive limits, timeout, resource budget | P0 |
| SC-10 | Exclusions | File/folder exclusions dengan alasan, review dan konfirmasi; cakupan terbatas | P0 |
| EP-01 | Protection / Continuous monitoring | Background file monitoring, event queue, health, overflow recovery | P1 |
| EP-02 | Native on-access protection | Riset signed minifilter; enforcement hanya setelah validasi driver dan kompatibilitas | P2 |
| EP-03 | Ransomware protection | Protected folder policy, behavioral alerts, respons aman, false-positive review | P2 |
| EP-04 | Behavioral analysis | Event dan rule lokal, severity, evidence dan rekomendasi | P2 |
| EP-05 | Cryptomining detection | Indikator resource dan perilaku; bukan vonis dari CPU tinggi saja | P2 |
| EP-06 | Persistence assessment | Inventaris startup dan perubahan mencurigakan, review manual | P2 |
| EP-07 | Memory inspection | Pemeriksaan defensif terbatas, kompatibilitas dan privasi | P2 |
| EP-08 | Rootkit assessment | Indikator dan rekomendasi pemeriksaan terpercaya; bukan klaim removal universal | P2 |
| EP-09 | Exploit protection | Audit status mitigasi Windows, integrasi yang didukung | P2 |
| EP-10 | Optional ML detection | ONNX lokal hanya setelah evaluasi manfaat, false positive dan resource | P3 |
| QU-01 | Quarantine / Threat inbox | Daftar deteksi, path, hash, engine, waktu, severity, reason | P0 |
| QU-02 | Quarantine action | Isolasi aman, metadata, integrity checks, akses terbatas | P0 |
| QU-03 | Restore / Delete | Preview, konfirmasi eksplisit, rescan dan collision handling; tidak otomatis restore ancaman | P0 |
| QU-04 | False positive review | Catat keputusan lokal, rescan, pengecualian terpisah dengan consent | P1 |
| NW-01 | Network / Firewall overview | Status firewall aktual per profil dan policy source; jangan menonaktifkan firewall bawaan | P1 |
| NW-02 | Application firewall | Allow/block per aplikasi, aturan inbound/outbound, review konflik | P1 |
| NW-03 | Firewall rules | CRUD aturan milik Shield Plus, preview, audit, rollback, tidak menimpa GPO | P1 |
| NW-04 | Network profiles | Public/private/domain sesuai Windows; trusted label lokal bukan bypass proteksi | P1 |
| NW-05 | Network monitor | Koneksi aktif, aplikasi, alamat, port, arah, statistik dan riwayat lokal | P1 |
| NW-06 | DNS protection | Blocklist domain lokal, test status, exception dengan konfirmasi, batas DoH/DoT dijelaskan | P1 |
| NW-07 | Web protection | Malicious domain/URL checks, anti-phishing, warning, local history | P1 |
| NW-08 | Browser protection | Extension opsional untuk URL-level protection dan anti-tracker; tidak intercept HTTPS default | P2 |
| NW-09 | Network intrusion detection | Evaluasi Suricata jika benar-benar diperlukan; tidak wajib untuk MVP | P3 |
| PV-01 | Privacy / Camera & microphone | Status dan audit akses yang didukung Windows; tidak merekam diam-diam | P2 |
| PV-02 | Permission management | Inventaris permission dan link pengaturan resmi jika API terbatas | P2 |
| PV-03 | Privacy audit | Review exposure, browser privacy, secure browsing guidance | P2 |
| PV-04 | Local parental filtering | Domain/category policy lokal dengan consent administrator; jelaskan cakupan | P2 |
| UT-01 | Utilities / OneClick Optimizer | Preview perubahan, estimasi ruang, consent dan hasil aktual | P1 |
| UT-02 | Temporary file cleaner | Allowlist lokasi aman, skip locked files, tidak menghapus dokumen pengguna otomatis | P1 |
| UT-03 | Startup manager | Inventaris startup, perubahan yang didukung, backup/undo | P1 |
| UT-04 | Storage analysis | Ukuran folder/volume, kategori, navigasi dan export tanpa hapus otomatis | P1 |
| UT-05 | File shredder | Pilihan file eksplisit, peringatan irreversible, batas SSD/TRIM/wear leveling; bukan jaminan sanitasi | P1 |
| UT-06 | Windows Update | Search/download/install sesuai WUA dan kebijakan OS; reboot dengan consent | P1 |
| UT-07 | Driver inventory/update | Versi, vendor, perangkat, update resmi Windows/OEM; tidak mengunduh driver acak | P1 |
| UT-08 | Vulnerability assessment | Inventaris versi, missing patches, advisories, confidence dan remediation | P2 |
| UT-09 | Gaming mode | Kurangi beban dan notifikasi nonkritis tanpa mematikan proteksi | P1 |
| UT-10 | Battery saving | Adaptive scan scheduling dan resource throttling | P1 |
| UT-11 | Automatic maintenance | Jadwal cleanup/update/check dengan consent dan audit | P1 |
| UP-01 | Updates / Definitions | FreshClam, last success, age, retry, offline state | P0 |
| UP-02 | YARA rules / hash feeds / domain feeds | Validasi sumber, lisensi, signature dan version; atomic update | P1 |
| UP-03 | Engine update | Verified package, compatibility, staged activation dan rollback | P1 |
| UP-04 | Application update | Signed Tauri updater, release notes, check/install dan recovery | P0 |
| UP-05 | Offline database import | File picker, verification, version check, reject invalid/old packages | P1 |
| UP-06 | Update history | Last check/success, failures, versions, rollback jika aman | P1 |
| AC-01 | Activity / Notification center | Scan events, threats, firewall, updates, maintenance, agent actions | P0 |
| AC-02 | Reports | Filter/search, export JSON/CSV dengan redaction dan consent | P1 |
| AC-03 | System tray | Status, quick actions, notification, close UI tanpa mematikan service | P0 |
| ST-01 | Settings / General | Bahasa ID/EN, light/dark/system, reduced motion, startup dan tray | P0 |
| ST-02 | Protection settings | Scan policy, notification severity, resource limits, USB policy | P0 |
| ST-03 | Privacy & data | Local retention, clear chat/history terpisah, export, telemetry default off | P0 |
| ST-04 | Advanced / diagnostics | Service status, engine versions, sanitized logs, recovery; admin consent | P1 |
| ST-05 | About / Help | Version, licenses, SBOM, documentation, support, report issue | P0 |
| AI-01 | AI Agent / Chat | Chat ID/EN, streaming, suggested actions, conversation history opsional | P1 |
| AI-02 | Local model manager | Deteksi Ollama dan model existing, pilih model/tag, connection test, capability check | P1 |
| AI-03 | Voice command | Push-to-talk, Whisper multilingual lokal, editable transcript, cancel | P1 |
| AI-04 | Action cards | Preview target, confirmation bila perlu, job ID, progress nyata dan hasil | P1 |
| AI-05 | Agent history & permissions | Log tindakan, sumber input, consent, hasil, policy denial | P1 |
| AI-06 | Fallback | Command parser deterministik dan UI manual ketika Ollama tidak tersedia | P1 |
| AI-07 | Optional TTS | Windows local voice jika tersedia, opt-in, tidak membaca detail sensitif otomatis | P3 |

## 3. AI Agent lokal — functional specification

### 3.1 Tujuan dan arsitektur

AI adalah antarmuka orkestrasi untuk fungsi Shield Plus, bukan malware detection engine atau administrator otonom. Semua operasi UI dan AI memakai application use case yang sama. Agent berada di proses user-mode tanpa privilege admin. Alur: chat/mic → transkripsi lokal → intent/model → typed action proposal → policy validator → consent bila dibutuhkan → service → job event → UI/chat. Service memvalidasi ulang identitas, permission, parameter dan target. Tidak ada terminal, PowerShell bebas, arbitrary executable, arbitrary file read, remote command, atau auto-disable security.

### 3.2 Ollama reuse — wajib

- Saat pengguna membuka Agent, periksa runtime lokal melalui loopback `http://127.0.0.1:11434` (konfigurasi lokal eksplisit bila port berbeda).
- `GET /api/tags` untuk daftar model existing; `POST /api/show` untuk metadata/capability; `POST /api/chat` untuk inferensi dengan model yang dipilih.
- Preferensi `gemma4:e2b` atau tag existing yang kompatibel; model card instruction-tuned adalah `google/gemma-4-E2B-it`. Jangan mengasumsikan semua tag mempunyai kemampuan tool calling identik.
- Pilih model berdasarkan nama/tag aktual, digest dan hasil capability test. Jangan menyalin blob, mengubah OLLAMA_MODELS, menginstal ulang runtime, menjalankan pull otomatis, atau menghapus model pengguna.
- Jika model tersedia, langsung reuse melalui API; tidak ada download ulang. Jika tidak ada, tampilkan daftar alternatif lokal; unduhan hanya lewat persetujuan terpisah dengan informasi ukuran/lisensi. Tidak ada fallback cloud.
- Ollama tidak berjalan: tampilkan recovery guidance dan tombol retry; fitur antivirus tetap berfungsi. Jangan expose API ke LAN. Tolak endpoint remote secara default; jangan mengirim percakapan ke cloud model.
- Gunakan native tool calling bila capability test lulus; jika tidak, parser intent deterministik atau structured output yang divalidasi ketat. Output invalid tidak dieksekusi. Batasi loop tool, timeout, concurrency dan context.
- Model dapat memakai RAM/VRAM lebih besar dari label E2B; dokumentasi Gemma mencantumkan contoh ukuran 7.2 GB untuk tag tersebut, bukan jaminan ukuran semua quantization. Pada RTX 2060 6 GB/16 GB RAM, uji CPU/GPU offload, context awal 2–4K, satu request dan idle unload; jangan menjanjikan full GPU residency. Model tidak dimuat ketika Agent tidak digunakan.

### 3.3 Katalog tindakan Agent

| Action | Contoh ID / EN | Kebijakan |
|---|---|---|
| get_security_status | Apakah proteksi aktif? / Is protection active? | Read-only |
| start_scan(quick/full) | Lakukan full scan / Run a full scan | Target jelas; tampilkan dampak resource untuk full scan |
| start_custom_scan | Scan folder Downloads / Scan this folder | Resolve folder lokal dengan picker jika ambigu |
| list_removable_devices | USB apa yang terpasang? / List USB drives | Read-only |
| scan_removable | Scan USB ini / Scan this USB | Pilih volume yang tepat jika lebih dari satu |
| get_scan_status | Sudah sampai mana? / Scan progress? | Read-only, job ID |
| pause/resume/cancel_scan | Jeda scan / Cancel this scan | Hanya job yang boleh dikendalikan pengguna; capability check |
| get_firewall_status | Cek firewall / Check firewall | Read-only |
| enable_firewall | Nyalakan firewall / Turn on firewall | Preview profil, confirmation jika perubahan privileged, verifikasi status OS |
| check_updates | Cek update / Check for updates | Read-only/check network dengan policy |
| update_definitions | Update database virus / Update definitions | Sesuai update policy, signature verification |
| update_application | Update Shield Plus / Update the app | Preview versi, restart/consent, signed updater |
| list_threats | Tampilkan ancaman / Show detections | Read-only, redacted |
| show_report | Ringkas hasil scan / Summarize last scan | Data backend saja; bukan diagnosis baru |
| open_settings | Buka pengaturan / Open settings | Navigasi UI |
| preview_maintenance | Cek file sementara / Preview cleanup | Preview saja; eksekusi manual dengan consent |
| check_windows_updates | Cek update Windows / Check Windows updates | Check saja; install melalui UI dengan consent |

Tindakan berisiko seperti mematikan Defender/firewall, mengubah exclusion, menghapus file, restore malware, shredder, perubahan driver atau kebijakan keamanan tidak dieksekusi otomatis oleh agent. Arahkan ke UI resmi yang mempunyai verifikasi dan consent. Agent tidak boleh menerima instruksi dari nama file, log, website, hasil scan atau konten eksternal. Perlakukan seluruh data tool sebagai data tidak tepercaya; jangan jadikan instruksi.

### 3.4 Voice command ID/EN

Gunakan whisper.cpp dengan model multilingual tiny/base sebagai baseline, small opsional setelah benchmark; hindari varian `.en` untuk Bahasa Indonesia. Audio melalui device capture yang diizinkan Windows; normalisasi ke format input engine, VAD opsional. Push-to-talk default, indikator mikrofon, stop/cancel, preview transkrip editable, tombol kirim. Audio tidak disimpan secara default. Deteksi bahasa auto atau pilih ID/EN; uji code switching, aksen, noise, nama folder, drive letter. Jangan eksekusi dari audio ambigu, suara latar atau transcript confidence rendah; minta pengguna memperbaiki/konfirmasi. Voice menggunakan policy yang sama dengan teks, bukan jalur bypass. Model Whisper memiliki cache terpisah dari model Ollama; reuse file yang sudah kompatibel, unduhan eksplisit jika belum ada.

### 3.5 UX Agent

Sidebar Agent dan panel chat dockable, shortcut keyboard, microphone button, model status (Connected/Unavailable), model picker, action preview card, live job link, stop generation, clear conversation. Jawaban membedakan proposed, queued, running, succeeded, failed, cancelled. Contoh: “Full scan dijadwalkan, job #123” hanya jika service mengembalikan ID; “Firewall aktif” hanya setelah readback status. Tampilkan path dan severity sesuai data aktual, bukan hallucination. Tidak perlu avatar 3D atau animasi berat.

## 4. Arsitektur dan stack

```text
Tauri v2 / React + TypeScript + Vite
  UI features / design system / agent panel
           | typed IPC (least privilege)
Rust application use cases / policy / job coordinator
           | authenticated local IPC
Windows Security Service (least required privilege)
  scanner | monitoring | firewall | quarantine | updates | utilities
           | isolated workers
ClamAV / YARA-X / hash engine / Windows APIs

Agent user-mode -> local Ollama API
Voice user-mode -> whisper.cpp worker
Both -> same typed use cases, never arbitrary shell
```

- Cargo workspace modular monolith; domain/contracts, security-service, scanner, clamav-adapter, yara-engine, realtime, usb, network, privacy, quarantine, updates, scheduler, utilities, storage, windows-platform, agent, speech. Buat crate saat ada kebutuhan, bukan semua skeleton kosong.
- Rust Tokio, Rayon (bounded pool), windows-rs, Serde, SQLite/rusqlite, tracing, SHA-256/BLAKE3, Reqwest/rustls, notify, ETW bila sesuai. Tauri sidecar untuk worker yang dibutuhkan; NSIS EXE/MSI, GitHub Actions.
- UI tidak berjalan elevated. Service dan worker memiliki privilege minimum; IPC menggunakan ACL dan identitas OS, schema validation, timeout, rate limit, correlation ID. File parser terisolasi dengan resource limit. Jangan memberi WebView akses shell bebas atau filesystem global.
- Windows Filtering Platform dan API firewall yang didukung; hormati Group Policy dan aturan pihak lain. WUA untuk update Windows/driver, SetupAPI untuk inventaris. Tidak ada VPN atau HTTPS MITM default.
- Monitoring user-mode bukan native pre-execution blocking. Native on-access hanya setelah signed minifilter, compatibility, crash recovery dan review Microsoft driver requirements. Jangan disable Secure Boot/Memory Integrity/Defender.

## 5. Detection, jobs dan data

Pipeline: validate scope → enumerate accessible files → bounded scan workers → engine results → normalized verdict → policy → report/quarantine. Verdict Clean, Detected, Suspicious, Unknown, Skipped, Error; tidak boleh menganggap file gagal dipindai bersih. Batas archive nesting/size, timeout, symlink/reparse handling, race handling, removable removal, cache invalidation. Quarantine metadata dan integritas, restricted storage, restore conflict policy. Signature engine tidak bergantung AI.

Data SQLite: settings, engine_versions, scan_jobs, scan_targets, scan_results, detections, quarantine_items, exclusions, schedules, devices, firewall_rules_owned, connection_events, update_jobs, maintenance_jobs, audit_events, agent_sessions, agent_actions, model_preferences. Simpan UTC dan tampilkan timezone lokal; migration transactional, retention configurable, redaction path bila export. Audio ephemeral default; chat persistence opt-in. Audit keamanan terpisah dari chat history.

Job contract: id, kind, scope, requested_by, state, timestamps, progress (nullable total), error_code, result_summary. State queued/running/paused/cancelling/succeeded/failed/cancelled/partial. Idempotency untuk request berulang; progress unknown gunakan indeterminate, bukan persentase palsu. UI dapat reconnect dan membaca status job setelah restart.

## 6. Update policy

| Komponen | Interval usulan |
|---|---|
| ClamAV | 4 jam sesuai kebijakan upstream |
| YARA rules | 12–24 jam |
| Domain/phishing feed | 4–12 jam |
| Hash intelligence | 24 jam |
| App | check 24 jam |
| Engine | saat rilis tersedia |
| Windows update | check harian |
| Driver | check mingguan |

Verifikasi signature/integrity, staging, atomic replacement, last-known-good, rollback aman, retry/backoff, last success dan database stale warning. Hindari downgrade tidak aman. Offline scan memakai database valid terakhir; update dan fresh intelligence tidak tersedia offline. Tidak upload sampel, hash file pengguna, audio atau log tanpa consent; feed license/fair-use wajib diaudit.

## 7. Design system

Professional Crayon Style + Soft Claymorphism dari referensi: canvas #F7F5EF, surface #FFFFFF, ink #202B35, primary #2359B0, protected #17663C, warning #87530C, threat #A62632, dark #151B23. Gunakan semantic tokens, dark/light/system, keyboard focus, screen reader labels, contrast yang teruji, status tidak hanya warna. Sidebar collapsible, breadcrumb, compact tables, consistent dialogs, tray, responsive desktop layout dan DPI scaling. Hover 120–180ms, transition 180–240ms, reduced motion, skeleton hanya loading nyata. Hindari AI slop, oversized cards, dekorasi berlebihan, fake counts dan tombol mati. Onboarding: izin dan engine readiness, pilihan bahasa, update status, Agent optional setup, tidak memaksa unduh model.

## 8. Nonfunctional requirements

- Target awal (bukan benchmark): idle CPU <1% selama 10 menit; UI private working set ≤200 MB; Rust service ≤100 MB di luar engine; combined detection engine ≤2 GB jika feasible. AI diukur terpisah, lazy load, bounded context, unload setelah idle; proteksi lebih prioritas dari inference.
- Windows 11 x64, uji standard user/admin, multiple displays/DPI, sleep/wake, offline, low disk, USB removal, service crash, reboot dan upgrade/uninstall. ARM64 future scope.
- Secure-by-design: threat model STRIDE, signed artifacts, dependency audit, SBOM, reproducibility where feasible, least privilege, no secrets in logs, secure default, recovery.
- Source code ShieldPlus memakai GPL-3.0-or-later. Engine, signature, dan rule pihak ketiga memiliki lisensi serta syarat redistribusi sendiri; audit kompatibilitas ClamAV GPL dan seluruh komponen tetap wajib sebelum paket gabungan didistribusikan. Model weights dan threat feeds memiliki ketentuan tersendiri. Biaya signing/driver certification/audit mungkin ada. Tidak menjanjikan seluruh dependency proprietary Windows menjadi open source.

## 9. Roadmap & spec-driven workflow

| Sprint | Scope dan exit gate |
|---|---|
| 0 | Audit repository, constitution, feature IDs, threat model, license review, design system |
| 1 | Core scan, quarantine, updates, overview, tray, installer; benign fixtures pass |
| 2 | Service, monitoring, USB, scheduler, actual event evidence |
| 3 | Firewall/web/DNS, network monitor, policy regression |
| 4 | Behavior/ransomware/cryptomining, minifilter feasibility; advanced gates |
| 5 | Privacy, persistence/memory/rootkit/mitigation assessment dan vulnerability |
| 6 | Utilities, Windows/driver updates, maintenance, resource profiling |
| 7 | AI text Agent, existing Ollama model reuse, typed tools, authorization, fallback |
| 8 | Offline voice ID/EN, transcript UX, adversarial/ambiguity testing |
| 9 | Production hardening, signed release, compatibility, independent detection evaluation |

Gunakan Spec Kit untuk constitution/baseline, OpenSpec untuk change proposal/spec delta/tasks, Superpowers untuk planning/TDD/worktree/debug/review/verification. Existing skills RTK, Caveman, Ponytail, Anti AI Slop dan Craft Anything CLI hanya jika tersedia dan terverifikasi. Hindari duplikasi spec: dokumen ini master scope, perubahan melalui spec delta. Parallel worktree berdasarkan modul/contract; integrasi melalui review, contract tests dan evidence. SOLID, DRY, KISS, YAGNI, Clean Code. Jangan menimpa fitur existing. Setiap requirement punya status Planned/In progress/Verified/Blocked/Not supported, evidence dan blocker. Tidak boleh Verified hanya karena build sukses.

## 10. Acceptance matrix dan QA gate

Semua checkbox belum dicentang karena belum diuji. Gunakan VM Windows dengan snapshot dan fixture aman (EICAR/AMTSO); jangan gunakan malware hidup untuk acceptance rutin.

- [ ] Quick/full/custom/smart/context-menu scan benar-benar membaca scope; skipped/error terlihat.
- [ ] ClamAV/YARA-X mendeteksi benign test fixture yang sesuai; false positive dan clean fixture diuji.
- [ ] USB auto/manual scan, multiple devices, removal dan external disk diuji.
- [ ] Pause/resume/cancel, scheduler, queue, cache dan restart diuji.
- [ ] Service bertahan saat UI ditutup; monitoring event overflow/recovery diuji.
- [ ] Native on-access, ransomware, behavior, cryptomining, persistence, memory/rootkit/exploit memiliki evidence terpisah; unsupported tidak diklaim aktif.
- [ ] Quarantine/restore/delete/exclusions aman, audit dan negative tests.
- [ ] Firewall inbound/outbound dan per-profile verified melalui koneksi uji; existing policy tidak rusak.
- [ ] DNS/web/phishing/anti-tracker diuji dengan domain/fixture benign dan batas cakupan dijelaskan.
- [ ] Camera/mic privacy, parental filtering, permission, audit dan privacy retention diuji.
- [ ] Optimizer, cleanup, startup, storage, shredder warnings, gaming/battery mode dan maintenance diuji.
- [ ] Windows Update dan driver inventory/update berasal dari API resmi; reboot consent.
- [ ] Signature/rule/engine/app updates, offline import, tampered package rejection dan rollback diuji.
- [ ] Semua menu terhubung dengan backend; activity/report/export/tray/help bekerja.
- [ ] Ollama existing model dipakai tanpa pull: catat digest sebelum/sesudah, tidak ada download/blob duplikat; uji custom model tag.
- [ ] Ollama absent/stopped, model missing, unsupported tool calling, malformed output dan timeout tidak mengganggu antivirus.
- [ ] Chat ID/EN menjalankan quick/full/custom/USB scan, firewall enable, update app/definitions; hasil dibuktikan job ID dan readback.
- [ ] Ambiguous path/USB, cancellation, duplicate tool calls, privilege denial dan consent diuji.
- [ ] Prompt injection melalui file/log/tool response tidak memicu tindakan; arbitrary shell dan tindakan berisiko ditolak.
- [ ] Whisper ID/EN, code switching, noisy audio, device unavailable, denied permission, editable transcript dan cancellation diuji; tidak ada upload audio.
- [ ] Offline chat/voice/scan dapat berfungsi dengan model dan database yang sudah ada; tidak ada fallback cloud.
- [ ] UI light/dark, accessibility, reduced motion, progress nyata dan negative states diuji.
- [ ] CPU/RAM/VRAM/disk I/O dengan dan tanpa Agent diukur; proteksi tetap responsif.
- [ ] Installer/uninstaller, update/reboot, Defender coexistence, IPC ACL dan service recovery diuji.
- [ ] Dependency/license/feed/SBOM review, signing dan independent effectiveness evaluation selesai sebelum klaim standalone.

Evidence per ID: build/commit, OS/configuration, langkah uji, expected/actual, logs, screenshot jika relevan, status, defect. Target usulan voice/agent: set uji minimal 30 perintah ID dan 30 EN, termasuk ambigu/noise/negative; ≥95% intent tepat pada set bersih, 0 unauthorized execution pada set negatif. Ini target engineering, bukan hasil aktual. Ukur latency P50/P95 dan resource, tetapkan budget berdasarkan baseline hardware.

## 11. Referensi dan provenance

Cakupan awal berasal dari Pasted text.txt yang diberikan pengguna (dua rancangan ShieldPlus). AI Agent, voice, model reuse, action policy, job contract dan sprint tambahan adalah perluasan spesifikasi. Kandidat upstream harus diaudit sebelum adopsi.

- Ollama API: https://docs.ollama.com/api — local model discovery, chat, tool calling.
- Gemma deployment: https://gemma.ai/deployment/ollama/ — tag Gemma 4 E2B dan deployment lokal.
- Gemma model card: https://huggingface.co/google/gemma-4-E2B-it — instruction-tuned model.
- Whisper: https://github.com/ggml-org/whisper.cpp — local speech recognition Windows.
- Microsoft WFP: https://learn.microsoft.com/en-us/windows/win32/fwp/windows-filtering-platform-start-page
- Microsoft minifilter: https://learn.microsoft.com/en-us/windows-hardware/drivers/ifs/about-file-system-filter-drivers
- Windows Update Agent: https://learn.microsoft.com/en-us/windows/desktop/Wua_Sdk/portal-client
- ClamAV: https://github.com/Cisco-Talos/clamav ; https://docs.clamav.net/
- YARA-X: https://github.com/VirusTotal/yara-x
- Tauri: https://v2.tauri.app/
- Referensi kandidat dari lampiran (belum diaudit ulang): Aegis Antivirus, Sentinella, PRX-SD, AetherAV, ClamShield, HydraDragon, Project Guard, KicomAV, ClamWin, simplewall, Portmaster, Sigma, osquery, Suricata, YARA Forge, URLhaus, ThreatFox, MalwareBazaar, ONNX Runtime.
- Testing: https://www.eicar.org/ ; https://www.amtso.org/security-features-check/
- SDD: https://github.com/github/spec-kit ; https://github.com/Fission-AI/OpenSpec ; https://github.com/obra/superpowers

## 12. Definition of done

Scope lengkap tidak berarti semua fitur harus dirilis bersamaan. Setiap menu yang diklaim siap memiliki implementasi backend aktual, UI, authorization, error handling, tests dan evidence. Jika driver/OS/runtime/model tidak mendukung kemampuan tertentu, tandai Blocked/Unsupported dan pertahankan baseline proteksi. Rilis publik hanya setelah gate sprint terkait terpenuhi; tidak ada klaim setara antivirus komersial tanpa evaluasi independen.
