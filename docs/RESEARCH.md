# Research references — 2026-11-30
Verified web references, not independent product benchmarks. Inspect license, maintenance, source, actual Windows build and threat model before reuse.
| Project / source | Role | Link |
|---|---|---|
| ClamAV | primary signature scanner; ClamOnAcc Linux only | https://docs.clamav.net/manual/Usage/Scanning.html |
| FreshClam | official signature updates | https://docs.clamav.net/manual/Usage/SignatureManagement.html |
| ClamAV intro | GPLv2 and system requirements | https://docs.clamav.net/ |
| YARA-X | Rust pattern matching | https://github.com/VirusTotal/yara-x |
| Aegis Antivirus | Rust/Tauri privilege separation reference; RTP described as planned | https://github.com/rounak1434/aegis-antivirus |
| PRX-SD | Rust multi-engine reference; claims require testing | https://github.com/openprx/prx-sd |
| simplewall | WFP rule management reference | https://github.com/henrypp/simplewall |
| Portmaster | application firewall/DNS reference, omit VPN-like services | https://github.com/safing/portmaster |
| Microsoft minifilter | official scanner sample | https://learn.microsoft.com/en-us/samples/microsoft/windows-driver-samples/scanner-file-system-minifilter-driver/ |
| Driver signing | production signing gate | https://learn.microsoft.com/en-us/windows-hardware/drivers/install/driver-signing |
| WFP sample | advanced network filtering reference | https://learn.microsoft.com/en-us/samples/microsoft/windows-driver-samples/windows-filtering-platform-sample/ |
| WUA | Windows/driver updates | https://learn.microsoft.com/en-us/windows/win32/api/_wua/ |
| Tauri capabilities | least privilege WebView | https://v2.tauri.app/security/capabilities/ |
| Tauri updater | signed app updates | https://v2.tauri.app/plugin/updater/ |
| Tauri sidecar | packaging external binaries | https://v2.tauri.app/develop/sidecar/ |
| OpenSpec | change governance | https://github.com/Fission-AI/OpenSpec |
| Superpowers | execution workflow (upstream referenced by OpenSpec docs) | https://github.com/obra/superpowers |
| Spec Kit | baseline specification (upstream referenced by OpenSpec docs) | https://github.com/github/spec-kit |
| RTK | log compression reference | https://github.com/rtk-ai/rtk |
| EICAR / AMTSO | planned benign functional test sources; verify current procedures | https://www.eicar.org/ / https://www.amtso.org/ |
Additional leads from supplied research, not independently verified in this pass: Sentinella, AetherAV, ClamShield, HydraDragon, Project Guard, KicomAV, ClamWin, URLhaus, ThreatFox, MalwareBazaar, YARA Forge, Sigma, osquery, Suricata. Treat as optional candidates; not required dependencies. Craft Anything CLI and Anti AI Slop exact upstream unresolved. Caveman/Ponytail names are workflow preferences; inspect actual installed skills. No repository stars or detection scores asserted.

## Official product and platform references reviewed for Revision 03

These sources support feature/workflow observations only; they do not establish comparative efficacy or independent UX research.

| Reference | Official source | Observation used |
|---|---|---|
| Bitdefender Total Security | [Consumer Support Center](https://www.bitdefender.com/consumer/support/answer/121668/) | Product groups protection, privacy, and utilities; user screenshots show persistent navigation, recommendations, and quick actions. Do not copy brand or claim copy. |
| ESET Windows home products | [ESET feature availability](https://support.eset.com/en/kb318-features-available-in-windows-eset-home-products?viewlocale=en_US) | Feature availability varies by product tier; make availability and unsupported state explicit. |
| Avira Security | [Avira Windows feature overview](https://support.avira.com/hc/en-us/articles/360015708037-Protection-with-Avira-Security-for-Windows) | Security, privacy, and performance are separate user jobs; optional account and paid tiers should not be mistaken for core local protection. |
| Malwarebytes | [Windows guide](https://help.malwarebytes.com/hc/en-us/articles/31589243166363-Malwarebytes-for-Windows-Guide), [scan settings](https://help.malwarebytes.com/hc/en-us/articles/41813847845275-Malwarebytes-for-Windows-scan-settings) | Scan configuration, quarantine, settings, privacy, and notifications are distinct workflows. |
| Windows Security | [App overview](https://support.microsoft.com/en-us/windows/security/windows-security/windows-security-app-overview), [protection history](https://support.microsoft.com/en-us/windows/security/windows-security/protection-history-in-the-windows-security-app) | Windows' built-in protection areas and action history are the coexistence baseline. |
| CCleaner | [Health Check](https://support.ccleaner.com/s/article/what-is-health-check), [Custom Clean](https://support.ccleaner.com/s/article/how-do-i-use-custom-clean?language=en_US) | Preview and user-selected cleanup choices reduce surprise; ShieldPlus maintenance must remain reversible and avoid a registry cleaner. |
| Portmaster | [Safing product page](https://safing.io/), [architecture overview](https://docs.safing.io/portmaster/architecture/core-service/core/) | Per-application connection visibility and DNS policy are separate network tasks; optional VPN-like functions are outside ShieldPlus scope. |
| simplewall | [Official repository](https://github.com/henrypp/simplewall) | Windows Filtering Platform policy management is a reference for a narrow firewall workflow, not a production dependency. |
| Aegis Antivirus | [Official repository](https://github.com/rounak1434/aegis-antivirus) | Rust/Tauri privilege-separated architecture is a reference only; repository claims are not independently reproduced here. |
| PRX-SD | [Official repository](https://github.com/openprx/prx-sd) | Cross-platform engine reference; the repository distinguishes Windows user-mode monitoring from planned minifilter enforcement. No engine dependency is selected. |
| ClamAV / FreshClam | [Windows FAQ](https://docs.clamav.net/faq/faq-win32.html), [signature management](https://docs.clamav.net/manual/Usage/SignatureManagement.html) | Windows packages exist; FreshClam requires configuration and official database source connectivity. Packaging and update integration still require a legal/security spike. |
| YARA-X | [VirusTotal repository](https://github.com/VirusTotal/yara-x) | Rust rule-matching library is a candidate; Windows compilation, feature set, and license obligations require a pinned spike before adoption. |
| Windows service, WFP, WUA, minifilter | [WFP architecture](https://learn.microsoft.com/en-us/windows-hardware/drivers/network/windows-filtering-platform-architecture-overview), [WUA API](https://learn.microsoft.com/en-us/windows/win32/wua_sdk/portal-client), [scanner minifilter sample](https://learn.microsoft.com/en-us/samples/microsoft/windows-driver-samples/scanner-file-system-minifilter-driver/), [driver signing](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/driver-signing) | Native integrations involve platform-specific service, COM, driver, signing, and recovery constraints; no implementation is justified by a documentation-only review. |
| Tauri trust boundary | [Tauri security model](https://v2.tauri.app/security/) | WebView and Rust core are separate trust domains; exposed commands must remain narrowly scoped and typed. |


## Revision 02 alignment
Canonical product feature IDs and business rules: [PRD](PRD.md); architecture and proposed ERD extensions: [ARCHITECTURE](ARCHITECTURE.md); [traceability](REQUIREMENTS_TRACEABILITY.md). Use [agent tool registry](AGENT_TOOLCHAIN.md), [revision workflow](REVISION_WORKFLOW.md) and [wireframe workflow](WIREFRAME_WORKFLOW.md) for current governance. Historical baseline remains intact; proposed schema/IPC additions require approved migration/change delta before implementation.
