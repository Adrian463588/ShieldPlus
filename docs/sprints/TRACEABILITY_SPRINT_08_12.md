# Sprint 08–12 traceability
Updated in Revision 14 from observed tests, live Ollama RTX 2060 benchmarks, Win32 release pipe smokes, Playwright verification, and NSIS packaging.

| Sprint | ID | Priority | Feature | Acceptance | Evidence | Status |
|---|---|---|---|---|---|---|
| 8 | E10-F01 | P0 | Discovery | API sehat -> daftar model aktual; API mati tetapi aplikasi terpasang -> status InstalledNotRunning; tidak terpasang -> Missing + deteksi ulang. | `ai_tests.rs`, `ollama-rtx2060-benchmark.txt` | VERIFIED |
| 8 | E10-F02 | P0 | Model picker | GET /api/tags + /api/ps + OLLAMA_MODELS tanpa membaca blob; deteksi 13 model lokal + 4 cloud. | `ollama.rs`, `ollama-rtx2060-benchmark.txt` | VERIFIED |
| 8 | E10-F03 | P0 | Local chat | POST /api/chat streaming NDJSON, cancel, timeout, malformed guard, fallback. | `ai_tests.rs`, `ollama-rtx2060-benchmark.txt` | VERIFIED |
| 8 | E10-F04 | P1 | Download opt-in | Validasi tag ketat, cek ruang disk >= 2 GiB, consent wajib sebelum `/api/pull`. | `ai_tests.rs`, `SettingsView.tsx` | VERIFIED |
| 8 | E10-F05 | P1 | Cloud opt-in | Local vs Cloud dipisah; probe benign + pesan 401 `ollama signin` eksplisit; mutasi diblokir pada mode Cloud. | `ai_tests.rs`, `ollama.rs` | VERIFIED |
| 8 | E10-F06 | P0 | Compatibility/resource | `/api/show` cek `tools`, warning model >5.4 GB untuk RTX 2060 6 GB, `num_ctx` 2048–4096, concurrency lock 1 stream. | `ollama.rs`, `backend.rs`, `ollama-rtx2060-benchmark.txt` | VERIFIED |
| 9 | E11-F01 | P0 | Chat panel | Tombol Assistant >=44px kanan bawah seluruh layar, drawer dock/overlay, Escape focus restore. | `assistant-open-1440.png`, `assistant-mobile-320.png` | VERIFIED |
| 9 | E11-F02 | P0 | Intent routing | EN/ID deterministic + tool schema + degraded fallback bila Ollama mati. | `ai_tests.rs`, `assistant.rs` | VERIFIED |
| 9 | E11-F03 | P0 | Scan action | Quick/full/custom/cancel memanggil `StartScan`/`CancelScan` service existing. | `assistant.rs`, `api.test.ts` | VERIFIED |
| 9 | E11-F04 | P0 | Maintenance | Cleanup preview/execute, EmptyRecycleBin, FreshClam, Windows Update lewat IPC berotorisasi & konfirmasi. | `assistant.rs`, `service_integration.rs` | VERIFIED |
| 9 | E11-F05 | P0 | Reports | Query read-only status/scan/storage/hardware/software nyata; tidak ada fabrikasi. | `assistant.rs`, `native-runtime-metrics.txt` | VERIFIED |
| 9 | E11-F06 | P0 | Authorization | `deny_unknown_fields`, firewall prompt injection, server-owned `requires_confirmation` & blokir mutasi Cloud. | `ipc_tests.rs`, `ai_tests.rs` | VERIFIED |
| 9 | E11-F07 | P1 | Conversation UX | Quick chips EN/ID, kartu konfirmasi aksi, pembatalan stream, session turns. | `AssistantDock.tsx` | VERIFIED |
| 10 | E12-F01 | P0 | Gap inventory | 10 repos dipetakan lengkap dengan commit SHA, lisensi SPDX, keputusan & file evidence. | `REPOSITORY_AUDIT.md`, `security_ops.rs` | VERIFIED |
| 10 | E12-F02 | P1 | Host integrity | Baseline SHA-256 + Authenticode user-approved di SQLite v3 + deteksi drift `modifiedHash`. | `service_integration.rs`, `native-runtime-metrics.txt` | VERIFIED |
| 10 | E12-F03 | P1 | Infostealer indicators | Canary sintetis tanpa kredensial di folder non-sistem; alert-only tanpa freeze proses. | `service_integration.rs`, `monitors.rs` | VERIFIED |
| 10 | E12-F04 | P1 | Static inspection | Parser PE bounded + `WinVerifyTrust`/Catalog verified pada `notepad.exe` dan file non-PE rusak. | `windows_adapters.rs`, `native-runtime-metrics.txt` | VERIFIED |
| 10 | E12-F05 | P1 | Detection correlation | Deduplikasi lintas ClamAV/YARA-X/Canary/Integrity di SQLite v3 (`correlated_threat`). | `storage_integration.rs`, `state.rs` | VERIFIED |
| 10 | E12-F06 | P2 | Advanced research | Sigma/Suricata/ML/kernel minifilter didokumentasikan eksplisit sebagai `Deferred`. | `security_ops.rs`, `REPOSITORY_AUDIT.md` | VERIFIED |
| 11 | E13-F01 | P0 | Cleanup coverage | Preview Temp, opt-in Chrome/Edge `Cache_Data` (tanpa password/cookie), dan query Recycle Bin + hapus terkonfirmasi. | `service_integration.rs`, `utilities_ops.rs` | VERIFIED |
| 11 | E13-F02 | P1 | Storage analyzer | Hidden count, access denied, skipped reparse & UI badge `Hidden`. | `windows_adapters.rs`, `utilities_ops.rs` | VERIFIED |
| 11 | E13-F03 | P1 | Startup review | `impactHint` deterministik + toggle reversibel `HKCU\...\Run`. | `system.rs`, `UtilitiesView.tsx` | VERIFIED |
| 11 | E13-F04 | P1 | Hardware monitor | Win32 CPU/RAM/Disk + DXGI `NVIDIA GeForce RTX 2060`; sensor thermal jujur `Unknown`. | `windows_adapters.rs`, `native-runtime-metrics.txt` | VERIFIED |
| 11 | E13-F05 | P1 | Installed software health | 500 entri aplikasi unik HKLM/HKCU lengkap dengan Publisher, Version, Size, Hive. | `windows_adapters.rs`, `native-runtime-metrics.txt` | VERIFIED |
| 11 | E13-F06 | P0 | Safety & chat parity | UI dan AI Assistant memanggil operasi IPC bertipe yang sama + `auth.rs` confirmation guard. | `assistant.rs`, `service_integration.rs` | VERIFIED |
| 12 | E14-F01 | P0 | Clean Crayon UI | FigCraft 145 nodes audit 100.0; Playwright 0 errors, 0 overflow `320-1440px`, Light/Dark + Escape focus restore. | `clean-crayon-v2-overview.png`, `screenshots/` | VERIFIED |
| 12 | E14-F02 | P0 | Regression | Workspace `fmt`, `clippy -- -D warnings`, 43 Rust tests, 6 Vitest specs, live Windows release smoke pass. | `TEST_RESULTS.md` | VERIFIED |
| 12 | E14-F03 | P0 | Security review | Prompt-injection, SSRF loopback, `deny_unknown_fields`, SID/confirmation auth lulus; license audit 672 pkg. | `SECURITY_REVIEW.md`, `sbom-spdx.json` | VERIFIED |
| 12 | E14-F04 | P0 | Performance | RTX 2060 `gemma4:e2b` latency/VRAM & concurrent scan contention diukur aktual (`29.59 MB` service RSS). | `ollama-rtx2060-benchmark.txt`, `native-runtime-metrics.txt` | VERIFIED |
| 12 | E14-F05 | P0 | Packaging | NSIS `.exe` (`9.43 MiB`) install/upgrade/uninstall pass lokal; EV Authenticode signing & clean VM pending. | `SHA256SUMS.txt`, `native-runtime-metrics.txt` | BLOCKED |
| 12 | E14-F06 | P0 | Release evidence | Manifest verified/blocked/deferred, SPDX SBOM, SHA-256, docs & OpenSpec lengkap tanpa publish sepihak. | `ACCEPTANCE.md`, `HANDOFF.md` | VERIFIED |
