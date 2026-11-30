# ShieldPlus — Product Requirements Document
Revision 03 | Status: Proposed | Owner: Product owner (TBD) | Approval: Pending | Target: Windows 11 x64

## 1. Executive overview
ShieldPlus is a local-first open-source Windows endpoint security and maintenance suite. Its product breadth is inspired by the supplied Bitdefender screens and previous PRD, not a claim of equal detection efficacy. The product solves fragmented security tools, paid feature restrictions and opaque background activity. Initial release complements Microsoft Defender; independent standalone protection is a separate release gate.

## 2. Business objectives and measures
| Objective | Proposed KPI / measurement |
|---|---|
| Transparent protection | 100% of exposed capabilities report actual health or Unknown/Unsupported |
| Reliable scans | All mandatory benign/EICAR/negative fixtures pass; measure false positives separately |
| Lightweight operation | Idle CPU <1% over 10 minutes; UI <=200 MiB; service <=100 MiB excluding engines; combined engine <=2 GiB target |
| Local-first | No required account/telemetry/backend; offline scans with last verified signatures |
| Safe maintenance | Every destructive operation has authorization, preview where applicable and audit |
| Maintainable releases | All mandatory requirements mapped to tests/evidence; zero unresolved release-blocking findings |
All KPIs are proposed targets, not measured results. Define baseline and hardware in S0.

## 3. Stakeholders and personas
| Role | Need / responsibility |
|---|---|
| Home user/student | Simple scan, clear status, low resource consumption |
| Developer/power user | Detailed results, exclusions, firewall rules, audit |
| Windows administrator | Elevated policy, updates, safe recovery |
| Product owner / BSA | Prioritize scope, validate business rules, accept UAT |
| Security engineer | Threat model, privileged boundary and release review |
| QA / release owner | Evidence, regression, installer, compatibility and sign-off |

## 4. Scope and constraints
In scope: all epics below. Out of scope: VPN, mandatory cloud, remote anti-theft, paid-only feeds, custom banking browser, BIOS flashing, registry cleaner, forced restart, live malware on personal host. Windows/WebView2 are platform dependencies, not open-source. Advanced rootkit/ELAM/on-access capabilities are gated, not MVP commitments.

## 5. Epic roadmap
| Epic | Sprint | Actor | Objective | Legacy requirement IDs |
|---|---|---|---|---|
| E00 Foundation & onboarding | S1 | New user / maintainer | Install, onboarding, environment checks, protection capability discovery, uninstall | OPS-01 REL-01 |
| E01 Malware scanning | S1 | Local user | On-demand detection and results | AV-01 AV-02 |
| E02 Threat response & quarantine | S1 | Local user / administrator | Contain and recover safely | AV-03 |
| E03 Updates & offline operation | S1 | Local user / maintainer | Maintain current trusted definitions | UP-01 |
| E04 Continuous protection & devices | S2 | Local user | Monitor changes and removable media | RT-01 USB-01 SC-01 |
| E05 Firewall & web security | S3 | Administrator / user | Control connections without VPN | NET-01 WEB-01 |
| E06 Advanced endpoint protection | S4 | Administrator | Behavioral detection and future enforcement | BEH-01 RTP-01 |
| E07 Privacy & vulnerability | S5 | Local user | Understand device and software exposure | PRIV-01 PRIV-02 VUL-01 |
| E08 System maintenance | S6 | Administrator / local user | Safe maintenance and updates | SYS-01 SYS-02 SYS-03 |
| E09 Operations & release | S7 | Maintainer / administrator | Reliable, auditable open-source release | OPS-01 REL-01 |

## Sprint 0 foundation backlog

Sprint 0 creates project artifacts and a non-privileged desktop shell. It does not implement protection features. Product feature IDs and detailed acceptance remain canonical here; feature-level sprint, dependency, and test crosswalk is in [REQUIREMENTS_TRACEABILITY](REQUIREMENTS_TRACEABILITY.md).

| ID / priority | Requirement | Dependency | Acceptance | Target |
|---|---|---|---|---|
| FND-01 / P0 | Establish constitution, stakeholders/personas, scope, MVP priorities, roadmap, DoR/DoD, and one canonical product baseline. | None | Constitution and product baseline are reviewable; every planned product feature keeps a unique ID and maps to target sprint, dependency, acceptance, test ID, and evidence status. | S0 |
| FND-02 / P0 | Review Rust/Tauri boundaries, C4 context/container/component views, deployment, data schema, IPC, threat boundaries, and architecture decisions. | FND-01 | Architecture review resolves schema authority and documents explicit unsupported/degraded behavior; no production capability is claimed. | S0 |
| FND-03 / P0 | Analyze named references and define information architecture, sitemap, user journeys, flows, and complete planned screen inventory. | FND-01 | Primary-source comparison and screenshot observations are separated; flows include alternative, permission, destructive, loading, empty, offline, degraded, and error states. | S0 |
| FND-04 / P0 | Establish original tokens and component rules; create low-fidelity frames for every planned screen, high-fidelity MVP views, and clickable critical journeys. | FND-03 | Editable design source and rendered exports exist; visual/accessibility review records contrast, focus, reduced motion, clipping, and honest prototype labels. | S0 |
| FND-05 / P0 | Create the minimum Cargo workspace, typed domain/IPC foundation, and Tauri v2 + React/TypeScript/Vite shell with navigation, theme, and local preference. | FND-01, FND-02, FND-04 | Windows build succeeds; read-only status reports unimplemented integrations as Unknown/Unsupported; no scanning, service privilege, or security setting mutation exists. | S0 |
| FND-06 / P0 | Establish test strategy, CI, formatting/lint/build scripts, lockfiles, tool inventory, and revision evidence. | FND-05 | Actual scripts and versions are recorded; applicable checks run with raw exit codes; missing tools and native gates remain explicitly BLOCKED/NOT RUN. | S0 |
| FND-07 / P0 | Assess core technology feasibility, compatibility, licensing, resource risks, and native enforcement gates. | FND-02 | Each requested technology has a source-backed feasibility status, proof-of-concept result or stated prerequisite; driver signing and on-access enforcement remain separate gates. | S0 |

Sprint 0 exit gate: FND-01 through FND-07 are reviewed, the minimal shell builds, and all unresolved evidence is labelled accurately. The Sprint 1 MVP is a Defender-complementary alpha for onboarding, actual on-demand scanning, safe quarantine, verified definition updates, and basic settings/tray. Firewall, monitoring, on-access enforcement, optimization, and independent standalone claims are outside that MVP.

## 6. Functional requirements and user stories
Priority: P0 required for its release slice; P1 planned; P2 research/gated; P3 optional. P0 in a later epic does not pull that epic into the Sprint 1 MVP. All runtime rows start NOT RUN. Given/When/Then acceptance uses real Windows evidence unless explicitly marked research.

### E00 — Foundation & onboarding
Business outcome: Install, onboarding, environment checks, protection capability discovery, uninstall. Primary actor: New user / maintainer. Dependency: approved constitution and threat model.
| Feature ID / priority | User story / requirement | Acceptance criteria |
|---|---|---|
| E00-F01 / P0 — Install & onboarding | As new user / maintainer, I need install & onboarding. Install signed package; show engine availability and offline state; no forced account. | Fresh VM install; unavailable engine shown degraded; cancel setup safely. |
| E00-F02 / P0 — Health dashboard | As new user / maintainer, I need health dashboard. Display actual per-capability health, definition age and last scan. | Disconnect service; dashboard becomes Unknown, never green. |
| E00-F03 / P0 — Tray & accessibility | As new user / maintainer, I need tray & accessibility. Close UI without stopping service; keyboard and screen reader navigation. | Close/reopen UI; service remains active; test 100–200% DPI. |

### E01 — Malware scanning
Business outcome: On-demand detection and results. Primary actor: Local user. Dependency: approved earlier platform contracts and applicable security gates.
| Feature ID / priority | User story / requirement | Acceptance criteria |
|---|---|---|
| E01-F01 / P0 — Quick scan | As local user, I need quick scan. Inspect documented risk locations including startup, downloads and temp. | Fixture in each supported location scanned; skipped paths counted. |
| E01-F02 / P0 — Full scan | As local user, I need full scan. Enumerate accessible fixed local volumes with bounded traversal. | Access-denied and reparse loops reported; cancellation works. |
| E01-F03 / P0 — Custom and context scan | As local user, I need custom and context scan. Select file/folder/drive or Explorer action; validate caller access. | Invalid path denied; selected scope scanned; no shell injection. |
| E01-F04 / P0 — Smart scan | As local user, I need smart scan. Reuse valid cache only for unchanged identity and engine generation. | Change file or rules; cache invalidated; scan runs again. |
| E01-F05 / P0 — Multi-engine verdict | As local user, I need multi-engine verdict. ClamAV and YARA-X results with coverage and reasons. | Benign file clean only with all required engines; EICAR and harmless YARA fixture detected; timeout unknown. |
| E01-F06 / P0 — Scan control and report | As local user, I need scan control and report. Queue, pause, resume, cancel, export redacted report. | Progress follows actual counters; unknown totals indeterminate; terminal job immutable. |

### E02 — Threat response & quarantine
Business outcome: Contain and recover safely. Primary actor: Local user / administrator. Dependency: approved earlier platform contracts and applicable security gates.
| Feature ID / priority | User story / requirement | Acceptance criteria |
|---|---|---|
| E02-F01 / P0 — Quarantine | As local user / administrator, I need quarantine. Isolate detected file with journal, ACL and verified hash. | Crash between move and DB commit recovered; no executable vault access. |
| E02-F02 / P0 — Restore and delete | As local user / administrator, I need restore and delete. Authorized restore with collision preview and explicit permanent-delete consent. | Restore hash matches; collision does not overwrite silently; unauthorized request denied. |
| E02-F03 / P0 — Exclusions | As local user / administrator, I need exclusions. Scoped exclusions with reason, confirmation and audit. | Excluded item reported skipped; policy revision conflict rejected. |

### E03 — Updates & offline operation
Business outcome: Maintain current trusted definitions. Primary actor: Local user / maintainer. Dependency: approved earlier platform contracts and applicable security gates.
| Feature ID / priority | User story / requirement | Acceptance criteria |
|---|---|---|
| E03-F01 / P0 — Signature updates | As local user / maintainer, I need signature updates. FreshClam official source, schedule and backoff. | Valid generation activates; offline preserves previous generation. |
| E03-F02 / P0 — Rule/feed updates | As local user / maintainer, I need rule/feed updates. Verified manifest, license and version checks. | Invalid signature, downgrade and corrupted bundle rejected. |
| E03-F03 / P0 — Application/engine updates | As local user / maintainer, I need application/engine updates. Signed staged updates, health validation and rollback. | Interrupted update leaves working generation; failed health check rolls back. |
| E03-F04 / P0 — Offline import | As local user / maintainer, I need offline import. Explicit local bundle import through same verification pipeline. | Unsigned or incompatible import rejected; definition age visible. |

### E04 — Continuous protection & devices
Business outcome: Monitor changes and removable media. Primary actor: Local user. Dependency: approved earlier platform contracts and applicable security gates.
| Feature ID / priority | User story / requirement | Acceptance criteria |
|---|---|---|
| E04-F01 / P0 — File monitoring | As local user, I need file monitoring. User-mode events, coalescing and reconciliation. | Create/write/rename triggers actual scan; overflow forces rescan; no pre-access claim. |
| E04-F02 / P0 — USB auto scan | As local user, I need usb auto scan. Detect mount readiness, removable volume identity and removal. | Physical USB fixture scanned; removal cancels or yields partial; never autorun. |
| E04-F03 / P0 — Scheduler | As local user, I need scheduler. Persist schedules, timezone and missed-run policy. | Reboot and DST tests; duplicate execution prevented. |
| E04-F04 / P0 — Resource profiles | As local user, I need resource profiles. Battery/gaming/idle budgets, bounded queue. | Throttle load under profile; baseline remains enabled. |

### E05 — Firewall & web security
Business outcome: Control connections without VPN. Primary actor: Administrator / user. Dependency: approved earlier platform contracts and applicable security gates.
| Feature ID / priority | User story / requirement | Acceptance criteria |
|---|---|---|
| E05-F01 / P0 — Application firewall | As administrator / user, I need application firewall. Inbound/outbound allow/block per application and profile. | Controlled endpoint confirms real enforcement; own-rule rollback preserves other rules. |
| E05-F02 / P0 — Network monitor | As administrator / user, I need network monitor. Show observable connections and process identity. | Unknown identity labelled unknown; no packet payload collection by default. |
| E05-F03 / P0 — DNS protection | As administrator / user, I need dns protection. Local domain policy with verified feeds. | Test domain blocked; resolver failure visible; DoH limitations disclosed. |
| E05-F04 / P0 — Browser protection | As administrator / user, I need browser protection. Optional extension for malicious URLs, anti-phishing and tracker blocking. | Test URL path blocked where supported; extension disconnected state visible; no TLS MITM. |

### E06 — Advanced endpoint protection
Business outcome: Behavioral detection and future enforcement. Primary actor: Administrator. Dependency: approved earlier platform contracts and applicable security gates.
| Feature ID / priority | User story / requirement | Acceptance criteria |
|---|---|---|
| E06-F01 / P1 — Ransomware monitoring | As administrator, I need ransomware monitoring. Bounded suspicious file activity detection; safe alert/response. | Benign simulator in isolated VM triggers evidence; no blanket process kill. |
| E06-F02 / P1 — Cryptomining and persistence | As administrator, I need cryptomining and persistence. Observable resource and startup signals with confidence. | Benign workloads assessed for false positives; heuristic not definite malware. |
| E06-F03 / P2 — Native on-access RTP | As administrator, I need native on-access rtp. Signed minifilter feasibility and enforcement gate. | Signed production-compatible driver, HVCI, I/O stress, timeout/recovery tests; otherwise BLOCKED. |
| E06-F04 / P1 — Remediation | As administrator, I need remediation. Explicit actions and limited recovery scope. | Test restore only verified backup; never promise universal ransomware recovery. |

### E07 — Privacy & vulnerability
Business outcome: Understand device and software exposure. Primary actor: Local user. Dependency: approved earlier platform contracts and applicable security gates.
| Feature ID / priority | User story / requirement | Acceptance criteria |
|---|---|---|
| E07-F01 / P1 — Camera/mic privacy | As local user, I need camera/mic privacy. Supported OS telemetry and permission guidance. | Known access visible; unavailable data marked unknown. |
| E07-F02 / P1 — Local parental filtering | As local user, I need local parental filtering. Local domain/category policy with authorized management. | Test blocklist applies; no remote tracking or unsupported app-wide claims. |
| E07-F03 / P2 — Secure browsing and antispam | As local user, I need secure browsing and antispam. Guidance; optional browser/email integration feasibility. | Unsupported integrations clearly labelled; no banking-browser parity claim. |
| E07-F04 / P1 — Vulnerability inventory | As local user, I need vulnerability inventory. OS/app versions, update findings and evidence/confidence. | Known test inventory matched; stale feed or unknown version visible. |
| E07-F05 / P2 — Memory/rootkit/exploit assessment | As local user, I need memory/rootkit/exploit assessment. Research gated; expose supported OS mitigation checks first. | No feature enabled until capability, authorization and independent validation documented. |

### E08 — System maintenance
Business outcome: Safe maintenance and updates. Primary actor: Administrator / local user. Dependency: approved earlier platform contracts and applicable security gates.
| Feature ID / priority | User story / requirement | Acceptance criteria |
|---|---|---|
| E08-F01 / P1 — Optimizer | As administrator / local user, I need optimizer. Preview allowlisted temporary files and estimated bytes. | Locked/protected files skipped; changed identity invalidates preview; no registry cleaner. |
| E08-F02 / P1 — Storage and startup | As administrator / local user, I need storage and startup. Read-only storage analysis and supported startup management. | Actual sizes shown; startup change reversible where supported. |
| E08-F03 / P1 — File shredder | As administrator / local user, I need file shredder. Explicit irreversible action, protected path denial, media caveats. | HDD best-effort verified on disposable fixture; SSD no erasure guarantee. |
| E08-F04 / P1 — Windows Update | As administrator / local user, I need windows update. WUA discovery, applicable update details and consent. | Actual WUA results; policy denied/reboot pending handled; no forced restart. |
| E08-F05 / P1 — Driver inventory and update | As administrator / local user, I need driver inventory and update. SetupAPI inventory and applicable WUA driver packages. | Publisher/version shown; signed applicable package only; failure and reboot state reported. |

### E09 — Operations & release
Business outcome: Reliable, auditable open-source release. Primary actor: Maintainer / administrator. Dependency: approved earlier platform contracts and applicable security gates.
| Feature ID / priority | User story / requirement | Acceptance criteria |
|---|---|---|
| E09-F01 / P1 — Activity and notifications | As maintainer / administrator, I need activity and notifications. Severity, deduplication, retention and redacted export. | Actual events correlated; no promotional popups; pagination works. |
| E09-F02 / P1 — Settings and policy | As maintainer / administrator, I need settings and policy. Persist settings with revision and authorization. | Conflict and invalid value handled; defaults documented. |
| E09-F03 / P0 — Supply chain and release | As maintainer / administrator, I need supply chain and release. SBOM, dependency/license review, signed installer and updates. | Clean VM install/upgrade/uninstall; signatures validated; no orphan own rules. |
| E09-F04 / P0 — Independent assurance | As maintainer / administrator, I need independent assurance. Compatibility, false positive and detection evaluation. | Standalone claim blocked until approved evidence; no test-only parity claim. |

## 7. Business rules
BR-01: Clean only when all required engines complete; errors, exclusions and encrypted archives are not clean. BR-02: UI health derives from current service capability state. BR-03: Global policy and destructive actions require authenticated authorized caller. BR-04: No action on stale preview or conflicting revision. BR-05: Offline mode preserves last verified generation and displays age. BR-06: No Defender/UAC/Secure Boot/HVCI disabling. BR-07: No data upload by default; update requests do not include local file data. BR-08: No unverified third-party driver. BR-09: Heuristics are confidence-labelled, not automatic proof. BR-10: Production release requires security and license review.

## 8. User experience and process requirements
Navigation: Overview, Protection, Scan, Network, Privacy, Quarantine, Utilities, Activity, Settings. Every screen must define loading, empty, error, disabled, disconnected, pending, success and accessible keyboard states. Use professional Crayon Style + restrained claymorphism, semantic colors, 120–240 ms motion and reduced-motion support. No fake progress or promotional popups. See DESIGN.md and WIREFRAME_WORKFLOW.md.

## 9. Nonfunctional requirements
| ID | Requirement | Verification |
|---|---|---|
| NFR-01 | Idle CPU <1% average, UI <=200 MiB, service <=100 MiB excluding engines, combined <=2 GiB target | Windows 11 x64 / 16 GB benchmark, 10 min idle, cold/warm scan and p95 IPC |
| NFR-02 | Status IPC p95 <150 ms target; bounded memory/queues/timeouts | Stress and disconnect tests |
| NFR-03 | Local data confidentiality, least privilege, authenticated IPC | Threat model and negative authorization tests |
| NFR-04 | Crash recovery, atomic updates, recoverable quarantine | Fault injection and reboot tests |
| NFR-05 | 1024×640 minimum, 100–200% DPI, keyboard, screen reader, reduced motion | Native Windows UI tests and screenshot review |
| NFR-06 | Open-source distribution and dependency obligations | SBOM, license review, signed release |
| NFR-07 | Compatibility with Defender and supported Windows policy | Clean VM matrix, firewall coexistence, no bypass |
| NFR-08 | Maintainability: small modules, typed contracts, migration tests | Review, clippy, tests, documented ADRs |

## 10. Delivery, UAT and governance
Definition of Ready: actor, scope, feature ID, acceptance, dependency, risk and owner recorded. Definition of Done: actual implementation, relevant regression/negative tests, raw evidence, security review, documentation and approved change delta. Product owner accepts business scope; security owner accepts safety gates; QA records VERIFIED/FAILED/BLOCKED/NOT RUN. No self-certified production readiness. No fixed dates until team estimates.

## 11. Risks, assumptions and dependencies
| Risk | Mitigation / owner |
|---|---|
| ClamAV memory/Windows on-access limitation | Scanner lead: benchmark and separate minifilter gate |
| Driver signing/compatibility cost | Windows lead: feasibility, official signing and independent validation |
| False positives/data loss | Security lead: safe quarantine and reversible policy |
| Feed terms and license conflicts | Release owner: audit before distribution |
| UI/agent mocks mistaken for actual protection | QA: real Windows evidence and explicit test labels |
| External design tools may require paid account | Design lead: optional, local SVG fallback |

## 12. Legacy requirement baseline (preserved)
Original requirement IDs and acceptance matrix remain valid; new feature IDs refine them rather than silently replacing them. See REQUIREMENTS_TRACEABILITY.md.

# Product requirements — ShieldPlus
Status: proposed | Target: Windows 11 x64 | Audience: home users, developers, students

## Goals and constraints
Free local security suite with feature breadth inspired by Bitdefender screenshots, not an assertion of equivalent protection. No VPN, cloud reputation requirement, ads, forced account or telemetry. Internet is needed for updates; offline scans use last verified data and show age. Initial releases complement Defender; standalone status only after driver, compatibility and independent detection gates. No proprietary engine redistribution. Windows itself is not open-source.

## Requirements and acceptance
| ID | Priority / sprint | Requirement | Actual acceptance |
|---|---|---|---|
| AV-01 | P0/S1 | Quick, full, custom and context-menu scan | Real files, quick scope documented, full accessible local volumes, exclusions/errors counted; cancel works; no fake progress |
| AV-02 | P0/S1 | ClamAV + YARA-X adapters | Benign fixture clean; EICAR detected by ClamAV; custom harmless rule detected by YARA-X; unavailable engine yields partial coverage |
| AV-03 | P0/S1 | Quarantine, restore, delete, exclusions | Hash verified after move/copy; restore collision safe; explicit authorization and audit; failed transaction recoverable |
| UP-01 | P0/S1 | FreshClam, rule and signed app updates | Real version changes, rejected invalid bundle, last-known-good rollback, offline state |
| RT-01 | P0/S2 | Continuous user-mode monitoring | Service survives UI exit; create/write/rename fixture triggers scan; overflow triggers reconciliation; label monitoring only |
| USB-01 | P0/S2 | Removable media scan | Actual USB insertion, mount readiness, removal/cancel, no autorun; scan result honest |
| SC-01 | P1/S2 | Scheduled scan, battery/gaming profiles | Reboot/missed schedule handled; profiles never disable baseline security |
| NET-01 | P0/S3 | Per-app inbound/outbound firewall, profiles, logs | Real controlled connection allow/block; atomic own-rule rollback; other firewall rules unchanged |
| WEB-01 | P1/S3 | DNS malicious domain filtering, optional browser extension | Local test domain blocked; DoH/alternate DNS limits shown; URL path checks only where observable; no TLS interception |
| BEH-01 | P1/S4 | Ransomware, cryptomining and suspicious persistence monitoring | Harmless simulator triggers bounded alert; false positives measured; no blanket kill on heuristic |
| RTP-01 | P1/S4–7 | On-access pre-execution/file-open enforcement | Signed minifilter on supported Windows with HVCI, concurrent I/O, timeout policy and compatibility tests; otherwise BLOCKED |
| PRIV-01 | P1/S5 | Camera/microphone activity and permission guidance | Supported OS signals verified, unknown apps marked unknown; no unsupported claim of interception |
| PRIV-02 | P2/S5 | Anti-tracker, secure browsing guidance, local parental filtering, antispam feasibility | Browser extension or DNS scope explicit; no custom banking browser or email client interception unless separately validated |
| VUL-01 | P1/S5 | OS/app vulnerability inventory, rootkit/memory/exploit assessment | Findings include evidence and confidence; incomplete coverage visible; use supported OS mitigations; advanced detection gated |
| SYS-01 | P1/S6 | Optimizer, temporary file cleanup, startup manager | Preview bytes and paths; safe allowlist; no registry cleaner, RAM booster or arbitrary service disabling; consent and undo where possible |
| SYS-02 | P1/S6 | File shredder | Explicit irreversible confirmation; refuse protected/system files; HDD best effort only; SSD/TRIM/COW caveat, no guaranteed erasure |
| SYS-03 | P1/S6 | Windows Update and driver inventory/update | WUA applicable signed updates, publisher/version shown, explicit install and reboot consent, report failure; no random driver sites |
| OPS-01 | P0/S1–7 | Settings, activity, notifications, tray, accessibility | Actual persisted preferences, health status, keyboard navigation, no misleading green status |
| REL-01 | P0/S7 | Signed installer, SBOM, audit, uninstall | Real install/upgrade/uninstall, no orphan own rules/services; independent security and detection evaluation before standalone claim |

## Out of scope
VPN, remote anti-theft tracking, cloud sandbox, credential/password manager, automatic registry tweaks, BIOS flashing, paid feeds, live malware handling on personal host. Remote anti-theft and full Safepay parity require distinct infrastructure/assurance and are not promised. Rootkit/ELAM and protected process integration are research gates, not MVP.

## UX and nonfunctional targets
UI usable at 1024×640 and 100–200% DPI; keyboard and screen reader; no fake numbers. Proposed performance budgets on Windows 11 / 16 GB: idle CPU <1% average over 10 minutes, UI private working set <=200 MiB, service excluding engines <=100 MiB, combined resident engine target <=2 GiB subject to benchmark; background scan CPU target <=30% normalized total with adaptive throttling. Record p95 IPC latency target <150 ms for lightweight status queries; never hide overload. No mandatory internet for local scanning. Security controls override UX shortcuts.
