# Windows validation

The Windows 11 Pro x64 local package and Rust regression ran at `b1413585fefd84c78b1b66ddbe079038188a9b85`. The native desktop smoke used the preceding `853169a` build. The later commit changes the Windows cleanup adapter and installer test fixture.

| Check | Status | Observed result |
|---|---|---|
| Rust format, strict Clippy and workspace tests | VERIFIED | All three commands exited 0. The default suite passed 46 tests and left five opt-in tests ignored. |
| ClamAV with its installed database | VERIFIED | Four opt-in benign tests passed in 37.69 s. They covered measured file progress, a missing target, cancellation during load and the oversized-file verdict. |
| Desktop build and frontend checks | VERIFIED | Typecheck, lint, five Vitest tests, Vite build and npm audit passed. npm reported zero vulnerabilities. |
| Cleanup scoped to a local session | VERIFIED | The isolated Windows service fixture offered six bytes, deleted the approved unchanged three-byte file, retained the edited neighbor and rejected replay. |
| Hosted Windows regression and service lifecycle | VERIFIED | The workspace passed on the hosted runner, including the earlier cleanup regression. The isolated Windows SCM test confirmed the service starts and recovers without the desktop. The foundation installer smoke also passed. |
| Hosted dependency policy | VERIFIED | `cargo audit` and `cargo deny check` exited 0. The audit reported one allowed unmaintained-dependency warning for `chrono 0.4.45` (RUSTSEC-2026-0543). |
| Local Ollama and saved file integrity | VERIFIED | Native WebView2 listed 17 eligible models, persisted the model selection, streamed a real local response and stopped an active stream. With a separate app identifier and disposable file, baseline approval survived reload, a content change was detected and explicit removal cleared the saved baseline. |
| Assistant viewport and focus | VERIFIED | The assistant stayed inside 1024×640, 1366×768 and 1920×1080 WebView2 viewports. Escape returned focus to the launcher. Windows DPI and assistive technology coverage remain open. |
| Local NSIS desktop payload | VERIFIED | Portable 7-Zip 26.06 extracted the desktop payload without installing the product. The CI hash function independently reproduced the extracted SHA-256 `0e0342a9278569a3b343a089fcb12b965c6577668e89c2ca6dd6a58c675825d3` from the standalone executable. Tauri applies its NSIS marker to the packed binary and restores the standalone one after packaging. |
| Authenticode for the local installer | BLOCKED | Windows reported `NotSigned`. No eligible certificate with a private key was available in the current user's certificate store. |

The isolated service idle sample ran for 127.8 s over 12 samples. Mean and peak private working set were 4.0 MiB. CPU was 0.004% of host capacity. A separate 627.9 s desktop and WebView2 idle sample averaged 94.6 MiB and peaked at 100.5 MiB private working set. Its host CPU measurement rounded to 0.000%. Service, scanner and Ollama contention and full process-tree budgets remain open.

In an isolated native QA session, Gemma 3 1B returned first text in 8,167 ms on the first request. The second request started alongside ClamAV 1.5.3 scanning one benign fixture and returned first text in 468 ms. ClamAV completed the scan in 17,711 ms and was still running when the assistant responded. The second request reused the warm runtime and model, so this pair demonstrates overlap and provides no controlled estimate of the cost of contention.

The local NSIS x64 file `ShieldPlus_0.1.0-alpha.2_x64-setup.exe` contains 9,769,108 bytes. Its verified SHA-256 is `1b6333af26559bf3d3e4813311a37991ee8ffc339ea2fc64e7b474b00d3fa0e3`. The local builder emitted 12 bundled resource hashes and an SPDX 2.3 inventory with 673 unique Cargo and npm packages.

The Windows runner rebuilds Sprint 7 and the candidate. CI-built bytes have separate provenance from the local file. The first baseline install failed the test's hash comparison because it used the unpatched executable. The test now computes the exact expected NSIS payload before installation. [First Windows validation run](https://github.com/Adrian463588/ShieldPlus/actions/runs/46729541997). [Current PR checks](https://github.com/Adrian463588/ShieldPlus/pull/11/checks).
