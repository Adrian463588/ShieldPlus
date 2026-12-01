# Revision 10 test results

| Test | Status | Result / limit |
|---|---|---|
| FreshClam isolated signature update | VERIFIED | FreshClam 1.5.3 updated the CVDs and reported main/daily/bytecode generations 63/28197/339. The database version was then recognized by ClamAV. Direct CLI update only; production update-manager integration is NOT RUN. [Raw update log](evidence/raw-logs/E03-F01_TC-FRESHCLAM-CLI_2026-12-01T004002Z.txt) |
| `shieldplus-scanner` ClamAV runtime integration test | VERIFIED | `cargo test -p shieldplus-scanner --test clamav_runtime --locked -- --ignored --nocapture`: exit 0, 1 passed, 0 failed; compile 2m56s and test 13.86s. Actual ClamAV scanned one benign repository fixture; no detection. This does not test EICAR or YARA-X. [Raw test log](evidence/raw-logs/E01-F01_TC-CLAMAV-RUNTIME_2026-12-01T010015Z.txt) |
| Native Windows Tauri Quick Scan | VERIFIED | Actual ClamAV process scanned isolated test targets; UI displayed the actual partial report and unavailable YARA-X state. See [native test record](evidence/test-results/E01-F01_TC-E01-F01_2026-12-01T005819Z.md). |
| SQLite persistence for native scan | VERIFIED | Read-only query found one persisted `quick`/`partial` job with counters matching the UI. No findings or detection rows were created. |
| ClamAV detection fixture / EICAR | NOT RUN | No EICAR or live malware was used on this host. |
| YARA-X production runtime | BLOCKED | No verified production rule bundle is configured. |
| Full/custom scan, cancellation, quarantine, update-manager integration | NOT RUN | Outside this narrow evidence slice. |
| Windows Service, monitoring, USB, scheduler | BLOCKED | Required service and background capabilities are absent or unverified. |
| Native screenshot export | NOT RUN | UI screenshot was inspected in-tool; no supported evidence-file export path was available. |

No benchmark, clean-install, installer, independent review, or security audit result is claimed.
