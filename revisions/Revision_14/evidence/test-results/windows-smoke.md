# Windows native smoke

Host Windows 11 Pro x64 build 26300. Baseline Sprint 7 commit d3c81b8. Browser driver Playwright Core 1.58.2 connected to the actual Tauri WebView2 process through a process-local loopback test endpoint. Test inputs were a disposable text fixture, the local Windows command executable read as bytes, and an installed Ollama model. The test script changes only its disposable text fixture and isolated WebView2 profile.

| Scenario | Actual result |
|---|---|
| Quick scan suggestion | Indonesian shortcut presented a reviewed action. Cancel dismissed it before dispatch. |
| Custom scan | Opened the existing scoped target-entry route. Focus returned to the Assistant control. |
| Device resources | CPU and memory values came from real Windows calls. Fixed-drive capacity was displayed. |
| SHA-256 and baseline | Native Tauri response matched the expected fixture hash. The baseline comparison detected a benign edit. |
| PE inspection | Displayed the PE machine and section count from the Windows command executable. Its embedded signature report was No embedded signature found. Catalog verification is outside this test. |
| Software inventory | 512 registry entries were returned, the configured UI maximum. No entry values were included in the log. |
| Ollama cold start, first attempt | The native UI reported a read timeout. A direct local Ollama call completed in 54.868 s and produced a real reply. The desktop read deadline was then increased to 120 s with the 180 s total cap retained. |
| Ollama local streaming, retry | Windows Tauri native UI received the first Gemma 3 1B reply after 8.078 s and completed after 8.088 s. Smoke command exited 0. |
| Cloud consent | The desktop refused the request when a cloud model was selected and the per-message checkbox was clear. |
| Rust suite and Clippy | Strict workspace Clippy exited 0. The Windows workspace tests exited 0 with 42 passed and 5 ignored in the default suite. |
| Frontend | TypeScript, ESLint, the Vite production build and 5 Vitest tests passed. npm audit reported zero vulnerabilities. |
| Release desktop executable | Native smoke exited 0. The picker preserved its selection after refreshing 17 eligible models. Gemma 3 1B first text arrived in 74.149 s and completed in 74.165 s while ClamAV regression ran separately. Stop cancelled an active text stream. Clear chat and Escape focus return passed. |
| ClamAV 1.5.3 | The four opt-in tests ran against an existing CVD database and benign fixtures. All four passed in 55.34 s. Coverage included measured progress, a missing target, an oversized input and cancellation. |

The reproducible command is documented in [Handoff](../../HANDOFF.md). See the [native release output](../raw-logs/native-release.ndjson) and [ClamAV results](../raw-logs/clamav-regression.txt). Native screenshots are local under `target/native-release/`. Exact final build status, timings and open scenarios are in the [acceptance record](../../ACCEPTANCE.md).
