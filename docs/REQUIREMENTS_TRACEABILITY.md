# Requirements traceability
Revision 03 proposed baseline. Product-feature acceptance remains in PRD; this file adds Sprint 0 requirements and a feature-level dependency/test crosswalk.

Revision 09 adds bounded persisted Quick Scan history listing and lookup under E01-F06.
Revision 10 verifies one isolated native Windows Quick Scan with ClamAV and persisted job metadata.
The [Sprint 0–2 review](../revisions/Revision_11/ACCEPTANCE.md) maps foundation and early product requirements.
[Revision 12](../revisions/Revision_12/ACCEPTANCE.md) tracks the SCM lifecycle and desktop process-status work for E00-F03.
[Revision 13](../revisions/Revision_13/ACCEPTANCE.md) integrates Sprint 0–7 across workspace Rust crates, Win32 service IPC, YARA-X/ClamAV scanning, Clean Crayon v2 Tauri desktop UI, Manifest V3 extension, SBOM/checksums, and the NSIS installer; hardware-, elevation-, VM-, and code-signing-gated controls remain truthfully `BLOCKED` or `NOT RUN`.

| Feature ID | Epic | Sprint | Priority | Feature | Legacy mapping (epic-level) | Acceptance | Evidence | Status |
|---|---|---|---|---|---|---|---|---|
| E00-F01 | E00 | S1 | P0 | Install & onboarding | OPS-01 REL-01 | Fresh VM install; unavailable engine shown degraded; cancel setup safely | [Revision 13 acceptance](../revisions/Revision_13/ACCEPTANCE.md) (NSIS silent install/upgrade/uninstall & degraded engine verified locally; clean VM & interactive cancel NOT RUN) | BLOCKED |
| E00-F02 | E00 | S1 | P0 | Health dashboard | OPS-01 REL-01 | Disconnect service; dashboard becomes Unknown, never green | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E00-F03 | E00 | S1 | P0 | Tray & accessibility | OPS-01 REL-01 | Close/reopen UI; service remains active; test 100–200% DPI | [Revision 13 screenshots](../revisions/Revision_13/evidence/screenshots/dashboard-desktop-1440.png) (Playwright 320–1440px, tray menu wired; interactive tray reopen & OS 200% DPI pending) | BLOCKED |
| E01-F01 | E01 | S1 | P0 | Quick scan | AV-01 AV-02 | Fixture in each supported location scanned; skipped paths counted | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E01-F02 | E01 | S1 | P0 | Full scan | AV-01 AV-02 | Access-denied and reparse loops reported; cancellation works | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E01-F03 | E01 | S1 | P0 | Custom and context scan | AV-01 AV-02 | Invalid path denied; selected scope scanned; no shell injection | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E01-F04 | E01 | S1 | P0 | Smart scan | AV-01 AV-02 | Change file or rules; cache invalidated; scan runs again | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E01-F05 | E01 | S1 | P0 | Multi-engine verdict | AV-01 AV-02 | Benign file clean only with all required engines; EICAR and harmless YARA fixture detected; timeout unknown | [Revision 13 runtime metrics](../revisions/Revision_13/evidence/native-runtime-metrics.txt) | VERIFIED |
| E01-F06 | E01 | S1 | P0 | Scan control and report | AV-01 AV-02 | Progress follows actual counters; unknown totals indeterminate; terminal job immutable | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E02-F01 | E02 | S1 | P0 | Quarantine | AV-03 | Crash between move and DB commit recovered; no executable vault access | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E02-F02 | E02 | S1 | P0 | Restore and delete | AV-03 | Restore hash matches; collision does not overwrite silently; unauthorized request denied | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E02-F03 | E02 | S1 | P0 | Exclusions | AV-03 | Excluded item reported skipped; policy revision conflict rejected | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E03-F01 | E03 | S1 | P0 | Signature updates | UP-01 | Valid generation activates; offline preserves previous generation | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E03-F02 | E03 | S1 | P0 | Rule/feed updates | UP-01 | Invalid signature, downgrade and corrupted bundle rejected | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E03-F03 | E03 | S1 | P0 | Application/engine updates | UP-01 | Interrupted update leaves working generation; failed health check rolls back | [Revision 13 acceptance](../revisions/Revision_13/ACCEPTANCE.md) (Update RPC/rollback UI ready; signed self-updater & EV Authenticode unavailable) | BLOCKED |
| E03-F04 | E03 | S1 | P0 | Offline import | UP-01 | Unsigned or incompatible import rejected; definition age visible | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E04-F01 | E04 | S2 | P0 | File monitoring | RT-01 USB-01 SC-01 | Create/write/rename triggers actual scan; overflow forces rescan; no pre-access claim | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E04-F02 | E04 | S2 | P0 | USB auto scan | RT-01 USB-01 SC-01 | Physical USB fixture scanned; removal cancels or yields partial; never autorun | [Revision 13 acceptance](../revisions/Revision_13/ACCEPTANCE.md) (USB DriveType detection implemented; physical USB unplug fixture unavailable) | BLOCKED |
| E04-F03 | E04 | S2 | P0 | Scheduler | RT-01 USB-01 SC-01 | Reboot and DST tests; duplicate execution prevented | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) (Duplicate suppression verified; VM reboot/DST soak pending) | NOT RUN |
| E04-F04 | E04 | S2 | P0 | Resource profiles | RT-01 USB-01 SC-01 | Throttle load under profile; baseline remains enabled | [Revision 13 runtime metrics](../revisions/Revision_13/evidence/native-runtime-metrics.txt) | VERIFIED |
| E05-F01 | E05 | S3 | P0 | Application firewall | NET-01 WEB-01 | Controlled endpoint confirms real enforcement; own-rule rollback preserves other rules | [Revision 13 security review](../revisions/Revision_13/SECURITY_REVIEW.md) (Non-admin reject & adapter implemented; elevated Windows Firewall mutation gated) | BLOCKED |
| E05-F02 | E05 | S3 | P0 | Network monitor | NET-01 WEB-01 | Unknown identity labelled unknown; no packet payload collection by default | [Revision 13 runtime metrics](../revisions/Revision_13/evidence/native-runtime-metrics.txt) | VERIFIED |
| E05-F03 | E05 | S3 | P0 | DNS protection | NET-01 WEB-01 | Test domain blocked; resolver failure visible; DoH limitations disclosed | [Revision 13 security review](../revisions/Revision_13/SECURITY_REVIEW.md) (Local DNS rules verified; elevated hosts sinkhole write gated) | BLOCKED |
| E05-F04 | E05 | S3 | P0 | Browser protection | NET-01 WEB-01 | Test URL path blocked where supported; extension disconnected state visible; no TLS MITM | `extensions/shieldplus-browser/manifest.json` (MV3 extension built; live browser DNR test harness pending) | NOT RUN |
| E06-F01 | E06 | S4 | P1 | Ransomware monitoring | BEH-01 RTP-01 | Benign simulator in isolated VM triggers evidence; no blanket process kill | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E06-F02 | E06 | S4 | P1 | Cryptomining and persistence | BEH-01 RTP-01 | Benign workloads assessed for false positives; heuristic not definite malware | [Revision 13 acceptance](../revisions/Revision_13/ACCEPTANCE.md) (Heuristics implemented; VM benign false-positive benchmark pending) | NOT RUN |
| E06-F03 | E06 | S4 | P2 | Native on-access RTP | BEH-01 RTP-01 | Signed production-compatible driver, HVCI, I/O stress, timeout/recovery tests; otherwise BLOCKED | [Revision 13 acceptance](../revisions/Revision_13/ACCEPTANCE.md) (Kernel minifilter requires WHQL/EV kernel signing) | BLOCKED |
| E06-F04 | E06 | S4 | P1 | Remediation | BEH-01 RTP-01 | Test restore only verified backup; never promise universal ransomware recovery | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E07-F01 | E07 | S5 | P1 | Camera/mic privacy | PRIV-01 PRIV-02 VUL-01 | Known access visible; unavailable data marked unknown | [Revision 13 runtime metrics](../revisions/Revision_13/evidence/native-runtime-metrics.txt) | VERIFIED |
| E07-F02 | E07 | S5 | P1 | Local parental filtering | PRIV-01 PRIV-02 VUL-01 | Test blocklist applies; no remote tracking or unsupported app-wide claims | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E07-F03 | E07 | S5 | P2 | Secure browsing and antispam | PRIV-01 PRIV-02 VUL-01 | Unsupported integrations clearly labelled; no banking-browser parity claim | [Revision 13 acceptance](../revisions/Revision_13/ACCEPTANCE.md) | VERIFIED |
| E07-F04 | E07 | S5 | P1 | Vulnerability inventory | PRIV-01 PRIV-02 VUL-01 | Known test inventory matched; stale feed or unknown version visible | [Revision 13 runtime metrics](../revisions/Revision_13/evidence/native-runtime-metrics.txt) | VERIFIED |
| E07-F05 | E07 | S5 | P2 | Memory/rootkit/exploit assessment | PRIV-01 PRIV-02 VUL-01 | No feature enabled until capability, authorization and independent validation documented | [Revision 13 runtime metrics](../revisions/Revision_13/evidence/native-runtime-metrics.txt) | VERIFIED |
| E08-F01 | E08 | S6 | P1 | Optimizer | SYS-01 SYS-02 SYS-03 | Locked/protected files skipped; changed identity invalidates preview; no registry cleaner | [Revision 13 runtime metrics](../revisions/Revision_13/evidence/native-runtime-metrics.txt) | VERIFIED |
| E08-F02 | E08 | S6 | P1 | Storage and startup | SYS-01 SYS-02 SYS-03 | Actual sizes shown; startup change reversible where supported | [Revision 13 runtime metrics](../revisions/Revision_13/evidence/native-runtime-metrics.txt) | VERIFIED |
| E08-F03 | E08 | S6 | P1 | File shredder | SYS-01 SYS-02 SYS-03 | HDD best-effort verified on disposable fixture; SSD no erasure guarantee | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E08-F04 | E08 | S6 | P1 | Windows Update | SYS-01 SYS-02 SYS-03 | Actual WUA results; policy denied/reboot pending handled; no forced restart | [Revision 13 runtime metrics](../revisions/Revision_13/evidence/native-runtime-metrics.txt) | VERIFIED |
| E08-F05 | E08 | S6 | P1 | Driver inventory and update | SYS-01 SYS-02 SYS-03 | Publisher/version shown; signed applicable package only; failure and reboot state reported | [Revision 13 runtime metrics](../revisions/Revision_13/evidence/native-runtime-metrics.txt) | VERIFIED |
| E09-F01 | E09 | S7 | P1 | Activity and notifications | OPS-01 REL-01 | Actual events correlated; no promotional popups; pagination works | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E09-F02 | E09 | S7 | P1 | Settings and policy | OPS-01 REL-01 | Conflict and invalid value handled; defaults documented | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| E09-F03 | E09 | S7 | P0 | Supply chain and release | OPS-01 REL-01 | Clean VM install/upgrade/uninstall; signatures validated; no orphan own rules | [Revision 13 SBOM](../revisions/Revision_13/evidence/sbom-spdx.json) & [checksums](../revisions/Revision_13/evidence/SHA256SUMS.txt) (NSIS install/upgrade/uninstall & SBOM verified; EV Authenticode & WiX MSI unavailable locally) | BLOCKED |
| E09-F04 | E09 | S7 | P0 | Independent assurance | OPS-01 REL-01 | Standalone claim blocked until approved evidence; no test-only parity claim | [Revision 13 acceptance](../revisions/Revision_13/ACCEPTANCE.md) (Independent AV lab testing required) | BLOCKED |

## Sprint 0 foundation requirements

| Feature ID | Sprint | Priority | Dependency | Acceptance | Test ID | Evidence | Status |
|---|---|---|---|---|---|---|---|
| FND-01 | S0 | P0 | None | Constitution, product baseline, persona/scope, MVP, roadmap, DoR/DoD, unique feature IDs, and canonical authority are reviewable. | TC-FND-01 | Docs baseline & [Revision 13](../revisions/Revision_13/OVERVIEW.md) | VERIFIED |
| FND-02 | S0 | P0 | FND-01 | C4, deployment, data, IPC, threat boundaries, and ADR review resolve conflicts and label unimplemented behavior. | TC-FND-02 | [Revision 13 security review](../revisions/Revision_13/SECURITY_REVIEW.md) | VERIFIED |
| FND-03 | S0 | P0 | FND-01 | Competitor evidence, UX findings, IA, sitemap, journeys, user flows, and complete planned screen inventory exist. | TC-FND-03 | `docs/DESIGN.md`, `design/specs/clean-crayon-v2.md` | VERIFIED |
| FND-04 | S0 | P0 | FND-03 | Editable low-fi frames cover all planned screens; MVP designs and clickable journeys have exports and visual/accessibility review. | TC-FND-04 | `design/clean-crayon-v2.figcraft` (score 100.0) & `design/exports/clean-crayon-v2-overview.png` | VERIFIED |
| FND-05 | S0 | P0 | FND-01, FND-02, FND-04 | Minimal Windows Tauri shell builds; typed read-only phase/status is truthful; navigation/theme/local preference work; no scanner/service privilege exists. | TC-FND-05 | [Revision 13 runtime metrics](../revisions/Revision_13/evidence/native-runtime-metrics.txt) & [test results](../revisions/Revision_13/TEST_RESULTS.md) | VERIFIED |
| FND-06 | S0 | P0 | FND-05 | Lockfiles, CI, script inventory, test/security strategy, and revision evidence are present; commands report actual result/status. | TC-FND-06 | [Revision 13 test results](../revisions/Revision_13/TEST_RESULTS.md) & `.github/workflows/ci.yml` | VERIFIED |
| FND-07 | S0 | P0 | FND-02 | Core technology and license risks have source-backed feasibility results or explicit prerequisites and status. | TC-FND-07 | [Revision 13 licenses](../revisions/Revision_13/evidence/LICENSE-THIRD-PARTY.md) & `deny.toml` | VERIFIED |

## Feature-level dependency and test crosswalk

Test IDs are planned identifiers, not test results. Each links the feature acceptance above to the applicable detailed scenario in `TEST_PLAN.md`; runtime feature tests remain `NOT RUN` until their target sprint.

| Feature ID | Target | Dependency | Planned test ID |
|---|---|---|---|
| E00-F01 | S1 | FND-05, FND-06 | TC-E00-F01 |
| E00-F02 | S1 | FND-02, FND-05 | TC-E00-F02 |
| E00-F03 | S1 | FND-04, FND-05 | TC-E00-F03 |
| E01-F01 | S1 | E00-F02, FND-05, FND-06 | TC-E01-F01 |
| E01-F02 | S1 | E00-F02, FND-05, FND-06 | TC-E01-F02 |
| E01-F03 | S1 | E00-F02, FND-02, FND-05 | TC-E01-F03 |
| E01-F04 | S1 | E01-F01, E01-F05 | TC-E01-F04 |
| E01-F05 | S1 | E01-F01, E01-F06, FND-07 | TC-E01-F05 |
| E01-F06 | S1 | E01-F01, FND-02, FND-05 | TC-E01-F06 |
| E02-F01 | S1 | E01-F05, FND-02, FND-06 | TC-E02-F01 |
| E02-F02 | S1 | E02-F01, FND-02 | TC-E02-F02 |
| E02-F03 | S1 | E01-F01, FND-02 | TC-E02-F03 |
| E03-F01 | S1 | FND-06, FND-07 | TC-E03-F01 |
| E03-F02 | S1 | FND-06, FND-07 | TC-E03-F02 |
| E03-F03 | S1 | E00-F01, FND-06 | TC-E03-F03 |
| E03-F04 | S1 | E03-F01, FND-02 | TC-E03-F04 |
| E04-F01 | S2 | E01-F01, E00-F02, FND-02 | TC-E04-F01 |
| E04-F02 | S2 | E01-F01, E01-F06, FND-02 | TC-E04-F02 |
| E04-F03 | S2 | E01-F06, FND-05 | TC-E04-F03 |
| E04-F04 | S2 | E04-F01, FND-06 | TC-E04-F04 |
| E05-F01 | S3 | FND-02, E00-F02, WFP feasibility gate | TC-E05-F01 |
| E05-F02 | S3 | E05-F01, FND-02 | TC-E05-F02 |
| E05-F03 | S3 | E05-F01, FND-07 | TC-E05-F03 |
| E05-F04 | S3 | E05-F03, browser capability review | TC-E05-F04 |
| E06-F01 | S4 | E04-F01, FND-02 | TC-E06-F01 |
| E06-F02 | S4 | E04-F01, FND-07 | TC-E06-F02 |
| E06-F03 | S4 | Driver signing/HVCI approval, FND-07 | TC-E06-F03 |
| E06-F04 | S4 | E02-F01, E06-F01 | TC-E06-F04 |
| E07-F01 | S5 | FND-02, supported Windows signals | TC-E07-F01 |
| E07-F02 | S5 | FND-02, policy and privacy review | TC-E07-F02 |
| E07-F03 | S5 | Product decision, supported integration | TC-E07-F03 |
| E07-F04 | S5 | E03-F02, FND-07 | TC-E07-F04 |
| E07-F05 | S5 | Authorization and independent validation | TC-E07-F05 |
| E08-F01 | S6 | FND-02, preview/rollback contract | TC-E08-F01 |
| E08-F02 | S6 | FND-02, reversible Windows adapter | TC-E08-F02 |
| E08-F03 | S6 | FND-02, storage-media limits | TC-E08-F03 |
| E08-F04 | S6 | FND-07, WUA policy/consent review | TC-E08-F04 |
| E08-F05 | S6 | E08-F04, signed publisher validation | TC-E08-F05 |
| E09-F01 | S7 | FND-02, E00-F02 | TC-E09-F01 |
| E09-F02 | S7 | FND-02, E00-F02 | TC-E09-F02 |
| E09-F03 | S7 | FND-06, all release gates | TC-E09-F03 |
| E09-F04 | S7 | Independent lab evidence and approval | TC-E09-F04 |

The feature-level crosswalk supersedes epic-level dependency inheritance for planning. Detailed acceptance and status remain in the feature table and acceptance matrix.

## Sprint 08–12 Extension Crosswalk (`E10`–`E14`)

See [Sprint 08–12 Traceability](sprints/TRACEABILITY_SPRINT_08_12.md) for detailed acceptance criteria and test cases. Live verification statuses are updated as each sprint passes its gate.

| Feature | Sprint | Dependencies | Verification Target | Current Status |
|---|---|---|---|---|
| E10-F01 | S8 | Local Ollama loopback runtime | TC-E10-F01 | VERIFIED |
| E10-F02 | S8 | E10-F01 (`/api/tags`, `/api/ps`, `OLLAMA_MODELS`) | TC-E10-F02 | VERIFIED |
| E10-F03 | S8 | E10-F02 (streaming NDJSON `/api/chat` + cancel) | TC-E10-F03 | VERIFIED |
| E10-F04 | S8 | E10-F02 (opt-in `/api/pull` + 2 GiB disk check) | TC-E10-F04 | VERIFIED |
| E10-F05 | S8 | E10-F02 (opt-in Cloud chat & `ollama signin` guidance) | TC-E10-F05 | VERIFIED |
| E10-F06 | S8 | E10-F01 (`/api/show` compatibility & single stream lock) | TC-E10-F06 | VERIFIED |
| E11-F01 | S9 | Clean Crayon UI (`AssistantDock`) | TC-E11-F01 | VERIFIED |
| E11-F02 | S9 | E10-F01, EN/ID intent schema & fallback | TC-E11-F02 | VERIFIED |
| E11-F03 | S9 | E11-F02, typed scan service commands | TC-E11-F03 | VERIFIED |
| E11-F04 | S9 | E11-F02, maintenance & update confirmation | TC-E11-F04 | VERIFIED |
| E11-F05 | S9 | E11-F03, truthful status/report queries | TC-E11-F05 | VERIFIED |
| E11-F06 | S9 | Security policy & prompt-injection guard | TC-E11-F06 | VERIFIED |
| E11-F07 | S9 | Suggested chips, confirmation cards & history UX | TC-E11-F07 | VERIFIED |
| E12-F01 | S10 | 10-repository SHA/SPDX/code audit | TC-E12-F01 | VERIFIED |
| E12-F02 | S10 | SQLite v3 + SHA-256 + Authenticode baseline | TC-E12-F02 | VERIFIED |
| E12-F03 | S10 | Service fs watch + alert-only synthetic canary | TC-E12-F03 | VERIFIED |
| E12-F04 | S10 | Bounded PE parser + `WinVerifyTrust`/Catalog | TC-E12-F04 | VERIFIED |
| E12-F05 | S10 | SQLite v3 cross-engine threat correlation | TC-E12-F05 | VERIFIED |
| E12-F06 | S10 | Deferral of Sigma/Suricata/ML/kernel drivers | TC-E12-F06 | VERIFIED |
| E13-F01 | S11 | Win32 Recycle Bin & opt-in browser `Cache_Data` | TC-E13-F01 | VERIFIED |
| E13-F02 | S11 | Storage analyzer reparse/access-denied/hidden counts | TC-E13-F02 | VERIFIED |
| E13-F03 | S11 | Startup impact hint + reversible Win32 toggle | TC-E13-F03 | VERIFIED |
| E13-F04 | S11 | Win32 CPU/RAM + DXGI GPU/VRAM (`Temp=Unknown`) | TC-E13-F04 | VERIFIED |
| E13-F05 | S11 | Publisher-enriched software inventory (read-only) | TC-E13-F05 | VERIFIED |
| E13-F06 | S11 | UI & Assistant maintenance API parity | TC-E13-F06 | VERIFIED |
| E14-F01 | S12 | FigCraft v2 + WCAG AA Clean Crayon audit | TC-E14-F01 | VERIFIED |
| E14-F02 | S12 | Native Windows runtime + E10–E13 regression | TC-E14-F02 | VERIFIED |
| E14-F03 | S12 | Prompt injection, SSRF, IPC & permission review | TC-E14-F03 | VERIFIED |
| E14-F04 | S12 | RTX 2060 latency + concurrent scan benchmarks | TC-E14-F04 | VERIFIED |
| E14-F05 | S12 | Signed NSIS/MSI + clean VM install/upgrade | TC-E14-F05 | BLOCKED |
| E14-F06 | S12 | SPDX SBOM, SHA-256 & Revision 14 evidence | TC-E14-F06 | VERIFIED |
| E15-F01 | S13 | Streaming `Preparing`/`Running` scan pipeline, ETA & ClamAV discovery (`BUG-001`, `BUG-002`) | TC-E15-F01 | VERIFIED |
| E15-F02 | S13 | Bounded concurrent scans (up to 3), independent Pause/Cancel, drive/file/folder pickers & post-quarantine history (`BUG-003`, `BUG-004`) | TC-E15-F02 | VERIFIED |
| E15-F03 | S13 | 5-channel Update Center (WinHTTP OS TLS GitHub Releases + FreshClam + SHA-256 installer verify + offline ZIP) (`BUG-005`, `BUG-006`) | TC-E15-F03 | VERIFIED |
| E15-F04 | S13 | Actionable Cleanup workflow (`Analyze -> Categories -> Clean -> Dialog Confirm -> Results`) (`BUG-007`) | TC-E15-F04 | VERIFIED |
| E15-F05 | S13 | Clean Crayon v2 visual polish, Light/Dark, EN/ID & Playwright responsive QA (`BUG-008`) | TC-E15-F05 | VERIFIED |
| E15-F06 | S13 | Native E2E suite, Revision 15 evidence, CI/PR green & `v0.1.0-alpha.3` release (`BUG-009`, `BUG-010`) | TC-E15-F06 | VERIFIED |
| E16-F01 | S14 | Version-scoped per-user Named Pipe, auto-connect, idempotent multi-scan (up to 4) & worker unwind guard | TC-E16-F01 | VERIFIED |
| E16-F02 | S14 | Windows Firewall wildcard/port COM fixes, native UAC `"runas"` helper, SQLite reconciliation & UI protocol/port/toggle/quick-block | TC-E16-F02 | VERIFIED |
| E16-F03 | S14 | Ollama `/api/tags` fast discovery, `think: false` for thinking models, HTTP 400 fallback, inline model switcher & rich telemetry summaries | TC-E16-F03 | VERIFIED |
| E17-F01 | S15 | Release `requireAdministrator` UAC launch manifest, `RuntimeStatus.serviceElevated` telemetry & `LocalSession` explicit user-SID pipe ACL | TC-E17-F01 | VERIFIED |
| E17-F02 | S15 | Inline Smart-Cache streaming progress in `run_scan_pipeline`, `4`-job UI concurrency parity & tray `Quick scan` service auto-connect | TC-E17-F02 | VERIFIED |
| E17-F03 | S15 | Firewall quoted/invalid app path validation (`InvalidInput` vs `Unauthorized`) & single-click safe profile enablement | TC-E17-F03 | VERIFIED |
| E17-F04 | S15 | Fast capability probing for 17+ Ollama models, staged HTTP 400 fallback preserving `think: false`, plain-text recovery on empty tool turns & action auto-connect | TC-E17-F04 | VERIFIED |
| E18-F01 | S16 | Single-pass directory discovery, immediate `Running` transition, transactional SQLite Smart Cache batching & partial-scan clean-file persistence | TC-E18-F01 | VERIFIED |
| E18-F02 | S16 | `15,000`-file ClamAV batching, 500ms DB-load keepalive heartbeat & two-phase progress weighting | TC-E18-F02 | VERIFIED |
| E18-F03 | S16 | `10s` cold pipe startup window, Ollama `keep_alive: "10m"`, `150s` chat read timeout & non-blocking model prewarm | TC-E18-F03 | VERIFIED |
| E18-F04 | S16 | `v0.1.0-alpha.6` NSIS installer + portable ZIP release packaging, live Windows 11 verification & Revision 18 evidence | TC-E18-F04 | VERIFIED |
| E19-F01 | S17 | Simplified Ponytail CI workflow (`ci.yml`), best-practice download-first `README.md` with full 9-screen dark gallery (`docs/screenshots/`) & `v0.1.0-alpha.7` release | TC-E19-F01 | VERIFIED |

The repository-enrichment harness reuses the earlier E15 numbering. Its continuation scope uses `S13R` IDs in [Revision 20](../revisions/Revision_20/ACCEPTANCE.md).

## Sprint 13 Repository Enrichment Crosswalk (`S13R-F01`–`S13R-F11`)

| Feature ID | Sprint | Acceptance Summary | Evidence | Status |
|---|---|---|---|---|
| S13R-F01 | S13R | Map 9 upstream references with pinned SHA, SPDX license & adoption disposition | [Revision 20](../revisions/Revision_20/ACCEPTANCE.md) | VERIFIED |
| S13R-F02 | S13R | Sidecar Restart Manager guard (exit 3), exclusive `service.lock` profile lock, alpha.7 -> alpha.8 upgrade, rollback & data preservation | [Revision 21](../revisions/Revision_21/ACCEPTANCE.md) & [Revision 22](../revisions/Revision_22/ACCEPTANCE.md) | VERIFIED |
| S13R-F03 | S13R | Scan engine provenance & delayed out-of-order threat correlation | [Revision 20](../revisions/Revision_20/ACCEPTANCE.md) | VERIFIED |
| S13R-F04 | S13R | Signed feed expiration (`expiresAtUnixSeconds`), untrusted key, corrupt JSON/YARA & rollback | [Revision 21](../revisions/Revision_21/ACCEPTANCE.md) (`scanner_pipeline_tests`) | VERIFIED |
| S13R-F05 | S13R | Incident timeline correlation, missing PID attribution stays `None`, Activity `canary`/`integrity` filters | [Revision 21](../revisions/Revision_21/ACCEPTANCE.md) (`service_integration`) | VERIFIED |
| S13R-F06 | S13R | Static PE parser (signed, unsigned packed `UPX0`, corrupt bounds) & host baseline rebaseline matrix | [Revision 21](../revisions/Revision_21/ACCEPTANCE.md) (`windows_adapters`) | VERIFIED |
| S13R-F07 | S13R | Unique alert-only canary markers latching once per activation & preserving user files | [Revision 20](../revisions/Revision_20/ACCEPTANCE.md) | VERIFIED |
| S13R-F08 | S13R | Quarantine payload/header tamper rejection, crash-journal recovery & metadata-only network view | [Revision 21](../revisions/Revision_21/ACCEPTANCE.md) | VERIFIED |
| S13R-F09 | S13R | 96-state Edge accessibility/100%-200% scaling suite & native WebView2 smoke pass; human OS DPI, Narrator/NVDA & interactive NSIS wizard remain `NOT RUN — HUMAN VALIDATION REQUIRED` | [Revision 22](../revisions/Revision_22/WINDOWS_MANUAL_ACCEPTANCE.md) | PARTIAL |
| S13R-F10 | S13R | Hosted Windows NSIS lifecycle & SBOM pass; EV Authenticode signing required before `v0.1.0-alpha.8` tag | [Revision 22](../revisions/Revision_22/ACCEPTANCE.md) | BLOCKED |
| S13R-F11 | S13R | Grounded Ollama evidence summaries citing record/job IDs, indirect prompt-injection sanitization & no authority expansion | [Revision 22](../revisions/Revision_22/ACCEPTANCE.md) (`ai_tests`) | VERIFIED |
