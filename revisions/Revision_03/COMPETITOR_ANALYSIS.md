# Competitor and reference analysis

**Method:** desk review of official public product/support pages plus the screenshots supplied with the Sprint 0 request. No commercial product was installed, exercised, benchmarked, or compared for efficacy. Findings describe user-task organization only.

## Feature and workflow comparison

| Reference | Product role | Observed workflow pattern | Lesson for ShieldPlus | Evidence limit |
|---|---|---|---|---|
| Bitdefender Total Security | Commercial endpoint suite | Persistent left navigation; dashboard recommendation and quick actions; Protection, Privacy, Utilities, Settings | Keep frequent tasks near the overview; explain recommendations and status sources | Supplied screenshots show layout only; not behavior or efficacy |
| ESET Windows home products | Commercial endpoint suite | Protection and scan functions vary by product tier | State availability by capability and edition; avoid ambiguous locked/disabled controls | Official feature table; no product session |
| Avira Security | Commercial/freemium suite | Protection, privacy, and performance are separate jobs | Keep security tasks distinct from optional tools and account features | Official support overview only |
| Malwarebytes for Windows | Commercial endpoint product | Scan configuration, quarantine, settings, privacy, and notifications are separate workflows | Make scan scope and quarantine review independent steps | Official guides only |
| Windows Security | Built-in Windows protection | Protection areas and Protection History provide the coexistence baseline | Link to Windows-owned controls; never imply ShieldPlus supersedes Defender | Official Microsoft help only |
| CCleaner | System maintenance utility | Health Check and Custom Clean separate suggested and user-selected cleanup | Preview explicit candidates; avoid silent or irreversible cleanup | Official support pages only; no operation tested |
| Portmaster | Open-source network monitor/firewall | Per-application network visibility and policy are distinct from scanning | Keep network scope separate; no VPN-like service in product core | Official product and architecture pages only |
| simplewall | Open-source WFP policy tool | Focused management of Windows Filtering Platform policy | Treat WFP changes as sensitive, reversible policy work | Repository read only; no rules changed |
| Aegis Antivirus | Open-source Rust/Tauri reference | Describes UI/backend privilege separation; real-time protection described as planned | Reuse concepts only after source and runtime review | Repository claims not reproduced |
| PRX-SD | Open-source multi-engine reference | User-mode filesystem monitoring; native minifilter discussed separately | Label monitoring accurately; do not collapse it into on-access protection | Repository claims not reproduced |

## Cross-product summary

| Capability | Commercial suites | Windows Security | Utility/network references | ShieldPlus Sprint 0 |
|---|---|---|---|---|
| Overview / recommendation | Common | Built in | Varies | Foundation-only dashboard, no invented health claim |
| On-demand scans | Common | Defender UI | Not primary | Design journey only; no file access |
| Quarantine/history | Common | Protection History | Varies | Empty design state; no vault or event store |
| Network rules/visibility | Suite-dependent | Firewall controls | Portmaster/simplewall focus | Unsupported; no WFP integration |
| Cleanup/optimizer | Often bundled | Limited | CCleaner focus | Not implemented; future preview-first scope |
| Accounts/cloud features | Often present | Microsoft account may integrate | Varies | No mandatory account or cloud data path |

## Sources

- [Bitdefender support center](https://www.bitdefender.com/consumer/support/answer/121668/)
- [ESET feature availability](https://support.eset.com/en/kb318-features-available-in-windows-eset-home-products?viewlocale=en_US)
- [Avira Windows protection](https://support.avira.com/hc/en-us/articles/360015708037-Protection-with-Avira-Security-for-Windows)
- [Malwarebytes Windows guide](https://help.malwarebytes.com/hc/en-us/articles/31589243166363-Malwarebytes-for-Windows-Guide) and [scan settings](https://help.malwarebytes.com/hc/en-us/articles/41813847845275-Malwarebytes-for-Windows-scan-settings)
- [Windows Security overview](https://support.microsoft.com/en-us/windows/security/windows-security/windows-security-app-overview) and [Protection History](https://support.microsoft.com/en-us/windows/security/windows-security/protection-history-in-the-windows-security-app)
- [CCleaner Health Check](https://support.ccleaner.com/s/article/what-is-health-check) and [Custom Clean](https://support.ccleaner.com/s/article/how-do-i-use-custom-clean?language=en_US)
- [Portmaster product](https://safing.io/) and [core architecture](https://docs.safing.io/portmaster/architecture/core-service/core/)
- [simplewall repository](https://github.com/henrypp/simplewall), [Aegis repository](https://github.com/rounak1434/aegis-antivirus), [PRX-SD repository](https://github.com/openprx/prx-sd)

