# Technical feasibility review

## Evidence boundary

Local Windows environment has Rust/Cargo 1.100.0, MSVC toolchain, Node/npm 24.11.0/11.6.1, WebView2 158.0.4370.45, and Tauri CLI 2.13.0. A typed Tauri command and platform-independent contract compile in the shell build. This validates only the selected build path and IPC shape, not a Windows service or security operation.

| Topic | Evidence / official reference | Assessment | Sprint 0 status |
|---|---|---|---|
| Tauri → Rust IPC | `get_foundation_status` command returns typed static state; [Tauri security model](https://v2.tauri.app/security/) | Narrow read-only command is buildable; runtime invocation must be exercised in the actual Tauri window | Build proof; runtime check pending |
| Windows Service lifecycle | Windows SCM lifecycle not prototyped | Requires service install/start/stop/recovery, identity, ACL, upgrade and uninstall spike in disposable VM | NOT RUN |
| ClamAV Windows | [Official Windows FAQ](https://docs.clamav.net/faq/faq-win32.html) | Windows packaging/engine behavior and license obligations need pinned, isolated build review; Linux ClamOnAcc is not evidence of Windows pre-access support | Research only; POC NOT RUN |
| FreshClam | [Official signature management](https://docs.clamav.net/manual/Usage/SignatureManagement.html) | Must validate signed/versioned database generation, safe staging, offline preservation and terms | Research only; POC NOT RUN |
| YARA-X | [VirusTotal repository](https://github.com/VirusTotal/yara-x) | Rust library candidate; Windows MSVC, rule format, resource limits, license and version spike required | Research only; POC NOT RUN |
| Removable devices | No device event code or authorized fixture used | Must handle mount readiness, volume identity, removal/cancel, no autorun; test in isolated Windows VM | NOT RUN |
| SQLite migration | Schema docs only; no SQLite dependency or migration runner | Need backup/rollback, single-writer, corruption and upgrade tests before choosing migration crate | NOT RUN |
| WFP | [Microsoft WFP architecture](https://learn.microsoft.com/en-us/windows-hardware/drivers/network/windows-filtering-platform-architecture-overview) | User-mode policy/API and kernel callout paths differ; firewall integration must preserve unrelated rules and support rollback | Docs only; POC NOT RUN |
| Windows Update Agent | [Microsoft WUA SDK](https://learn.microsoft.com/en-us/windows/win32/wua_sdk/portal-client) | COM/WUA inventory and consent/reboot policy require a Windows-only spike | Docs only; POC NOT RUN |
| Native on-access protection | [Microsoft scanner minifilter sample](https://learn.microsoft.com/en-us/samples/microsoft/windows-driver-samples/scanner-file-system-minifilter-driver/) | A user-mode watcher is not pre-access enforcement; minifilter signing, HVCI, I/O latency, deadlock, fail-open/closed and rollback gates remain | BLOCKED pending signed-driver lab and review |
| Driver signing | [Microsoft driver signing](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/driver-signing) | Do not ship test-signed drivers; production distribution/signing channel and certification cost require owner decision | Research only; no driver built |
| Licensing/distribution | Primary project/vendor licenses reviewed at repository pages; no SBOM/license report generated for runtime dependencies yet | GPL-3.0-or-later project proposal and ClamAV/engine distribution obligations need legal/release review | BLOCKED pending dependency/packaging review |

## Dependencies and feasibility gates

1. Pin candidate engine releases and build on clean Windows x64 MSVC with the intended license features.
2. Verify child-process launch, bounded IPC, timeout/termination, exit semantics, output parsing, and signature freshness using benign fixtures.
3. Verify FreshClam source terms, authenticated downloads, database staging/rollback, and offline behavior.
4. Exercise service identity, ACLs, upgrade/uninstall, and UI disconnect/reconnect in a disposable Windows VM.
5. Keep WFP, WUA, removable-device, and driver experiments isolated from the development host.
6. Do not change Defender, Secure Boot, HVCI, UAC, or Windows Firewall to make a proof pass.

