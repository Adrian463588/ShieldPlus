# Reference inventory and proposed gap matrix — 2026-12-01
Public repository descriptions inspected, not source/build/license audit. Actual ShieldPlus source was not provided (ZIPs contain planning docs). Existing means baseline planned, not verified implementation. Every candidate requires commit, license, source path, test and approved disposition before implementation. Never execute downloads from references.

| Reference | Public description / scope | Baseline overlap | Candidate / disposition |
|---|---|---|---|
| [Blade](https://github.com/blade391off/Blade-Antivirus) | Native C++ on-demand scanner | E01, E04 resource profiles | Compare throughput and on-demand resource control; reuse existing scanner, S10/S12 |
| [a-better-antivirus](https://github.com/vulnix0x4/a-better-antivirus) | Synthetic credential decoys for infostealer detection | E06 behavior | S10 alert-only synthetic canary research; no real credentials, no automatic process freezing |
| [HydraDragon](https://github.com/HydraDragonAntivirus/HydraDragonAntivirus) | Claims static/dynamic analysis, ClamAV, YARA-X, Sigma, Suricata, ML, kernel/hypervisor | E01, E05–E07 | S10 static metadata and correlation; evaluate other engines only with demonstrated gap; defer dynamic/kernel/hypervisor |
| [ST-SoftwareTool](https://github.com/SIImole-ofc1/ST-SoftwareTool) | Windows hardware/system management, hidden-file visibility | E07/E08 | S11 hardware monitor and hidden-file inventory read-only if justified; no blanket blocking of installs |
| [Webroot repository](https://github.com/boxaccount/webroot-secureanywhere-antivirus) | Cloud protection/antiphishing description | E05/E07 | Reference only; not verified open-source engine; no downloads or proprietary reuse; no cloud sample upload |
| [SecurityGuard](https://github.com/Ahasun-h/SecurityGuard) | Host integrity, supply-chain security | E03/E07/E09 | S10 integrity baseline and signed provenance metadata; verify OS compatibility |
| [KillingTheRats](https://github.com/OCode3546/KillingTheRats) | Flutter UI and ClamAV C core, Windows/macOS | E01–E03 | Compare real scan UX, packaging and error states; no Flutter migration |
| [G Data guide](https://github.com/zain-hass/G-Data-Total-Security-Windows-Guide) | Windows setup guide | E00/E09 | Guide only; onboarding comparison, no proprietary binaries or code reuse |
| [PYAS](https://github.com/87owo/PYAS) | Claims ML/YARA/cloud/kernel behavioral protection | E01/E06/E07 | S10 compare evidence correlation, offline ML research only if justified; defer kernel/cloud sample processing |
| [clamui](https://github.com/linx-systems/clamui) | ClamAV desktop GUI | E01/E02/E03 | Compare UX and scan/update controls; verify Windows support before borrowing ideas |

## Required output from agent
For each repo record URL, pinned SHA, date, license/SPDX, maintenance, relevant source/test paths, platform, claimed vs tested capability, current ShieldPlus code/test evidence, overlap ID, risks, dependencies, performance, decision (reuse/repair/new/defer/reject), owner and acceptance. A guide or no license is reference-only. No repo star/detection score asserted. Validate candidate on benign fixtures, independently review any dependency and comply with redistribution terms. Do not duplicate a working feature just to satisfy reference count.
