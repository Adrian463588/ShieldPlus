# Requirements traceability
Revision 03 proposed baseline. Product-feature acceptance remains in PRD; this file adds Sprint 0 requirements and a feature-level dependency/test crosswalk. No runtime security implementation is claimed.

Revision 09 adds bounded persisted Quick Scan history listing and lookup under E01-F06. This is implementation evidence only; the full feature row remains `NOT RUN` until cancellation/failure recovery, full IPC/service ownership, export/privacy, and native end-to-end acceptance are verified.
Revision 10 verifies one isolated native Windows Quick Scan with ClamAV and persisted job metadata. This is partial test evidence only; E01-F01, E01-F05, E01-F06, and the Sprint 1/2 acceptance gates remain `NOT RUN` or `BLOCKED` until their full criteria are met. See [Revision 10 test evidence](../revisions/Revision_10/evidence/test-results/E01-F01_TC-E01-F01_2026-12-01T005819Z.md).

The [Sprint 0–2 review](../revisions/Revision_11/ACCEPTANCE.md) maps each foundation and product requirement to current evidence. [Revision 11 tests](../revisions/Revision_11/TEST_RESULTS.md) cover the development installer build and ClamAV diagnostics, limits, missing targets and cancellation. Product gates for Sprint 1 and 2 remain blocked.

[Revision 12](../revisions/Revision_12/ACCEPTANCE.md) tracks the SCM lifecycle and desktop process-status work for E00-F03 and documents the remaining dependencies of E04-F01–E04-F04.
| Feature ID | Epic | Sprint | Priority | Feature | Legacy mapping (epic-level) | Acceptance | Evidence | Status |
|---|---|---|---|---|---|---|---|---|
| E00-F01 | E00 | S1 | P0 | Install & onboarding | OPS-01 REL-01 | Fresh VM install; unavailable engine shown degraded; cancel setup safely | Pending | NOT RUN |
| E00-F02 | E00 | S1 | P0 | Health dashboard | OPS-01 REL-01 | Disconnect service; dashboard becomes Unknown, never green | Pending | NOT RUN |
| E00-F03 | E00 | S1 | P0 | Tray & accessibility | OPS-01 REL-01 | Close/reopen UI; service remains active; test 100–200% DPI | Pending | NOT RUN |
| E01-F01 | E01 | S1 | P0 | Quick scan | AV-01 AV-02 | Fixture in each supported location scanned; skipped paths counted | Pending | NOT RUN |
| E01-F02 | E01 | S1 | P0 | Full scan | AV-01 AV-02 | Access-denied and reparse loops reported; cancellation works | Pending | NOT RUN |
| E01-F03 | E01 | S1 | P0 | Custom and context scan | AV-01 AV-02 | Invalid path denied; selected scope scanned; no shell injection | Pending | NOT RUN |
| E01-F04 | E01 | S1 | P0 | Smart scan | AV-01 AV-02 | Change file or rules; cache invalidated; scan runs again | Pending | NOT RUN |
| E01-F05 | E01 | S1 | P0 | Multi-engine verdict | AV-01 AV-02 | Benign file clean only with all required engines; EICAR and harmless YARA fixture detected; timeout unknown | Pending | NOT RUN |
| E01-F06 | E01 | S1 | P0 | Scan control and report | AV-01 AV-02 | Progress follows actual counters; unknown totals indeterminate; terminal job immutable | Pending | NOT RUN |
| E02-F01 | E02 | S1 | P0 | Quarantine | AV-03 | Crash between move and DB commit recovered; no executable vault access | Pending | NOT RUN |
| E02-F02 | E02 | S1 | P0 | Restore and delete | AV-03 | Restore hash matches; collision does not overwrite silently; unauthorized request denied | Pending | NOT RUN |
| E02-F03 | E02 | S1 | P0 | Exclusions | AV-03 | Excluded item reported skipped; policy revision conflict rejected | Pending | NOT RUN |
| E03-F01 | E03 | S1 | P0 | Signature updates | UP-01 | Valid generation activates; offline preserves previous generation | Pending | NOT RUN |
| E03-F02 | E03 | S1 | P0 | Rule/feed updates | UP-01 | Invalid signature, downgrade and corrupted bundle rejected | Pending | NOT RUN |
| E03-F03 | E03 | S1 | P0 | Application/engine updates | UP-01 | Interrupted update leaves working generation; failed health check rolls back | Pending | NOT RUN |
| E03-F04 | E03 | S1 | P0 | Offline import | UP-01 | Unsigned or incompatible import rejected; definition age visible | Pending | NOT RUN |
| E04-F01 | E04 | S2 | P0 | File monitoring | RT-01 USB-01 SC-01 | Create/write/rename triggers actual scan; overflow forces rescan; no pre-access claim | Pending | NOT RUN |
| E04-F02 | E04 | S2 | P0 | USB auto scan | RT-01 USB-01 SC-01 | Physical USB fixture scanned; removal cancels or yields partial; never autorun | Pending | NOT RUN |
| E04-F03 | E04 | S2 | P0 | Scheduler | RT-01 USB-01 SC-01 | Reboot and DST tests; duplicate execution prevented | Pending | NOT RUN |
| E04-F04 | E04 | S2 | P0 | Resource profiles | RT-01 USB-01 SC-01 | Throttle load under profile; baseline remains enabled | Pending | NOT RUN |
| E05-F01 | E05 | S3 | P0 | Application firewall | NET-01 WEB-01 | Controlled endpoint confirms real enforcement; own-rule rollback preserves other rules | Pending | NOT RUN |
| E05-F02 | E05 | S3 | P0 | Network monitor | NET-01 WEB-01 | Unknown identity labelled unknown; no packet payload collection by default | Pending | NOT RUN |
| E05-F03 | E05 | S3 | P0 | DNS protection | NET-01 WEB-01 | Test domain blocked; resolver failure visible; DoH limitations disclosed | Pending | NOT RUN |
| E05-F04 | E05 | S3 | P0 | Browser protection | NET-01 WEB-01 | Test URL path blocked where supported; extension disconnected state visible; no TLS MITM | Pending | NOT RUN |
| E06-F01 | E06 | S4 | P1 | Ransomware monitoring | BEH-01 RTP-01 | Benign simulator in isolated VM triggers evidence; no blanket process kill | Pending | NOT RUN |
| E06-F02 | E06 | S4 | P1 | Cryptomining and persistence | BEH-01 RTP-01 | Benign workloads assessed for false positives; heuristic not definite malware | Pending | NOT RUN |
| E06-F03 | E06 | S4 | P2 | Native on-access RTP | BEH-01 RTP-01 | Signed production-compatible driver, HVCI, I/O stress, timeout/recovery tests; otherwise BLOCKED | Pending | NOT RUN |
| E06-F04 | E06 | S4 | P1 | Remediation | BEH-01 RTP-01 | Test restore only verified backup; never promise universal ransomware recovery | Pending | NOT RUN |
| E07-F01 | E07 | S5 | P1 | Camera/mic privacy | PRIV-01 PRIV-02 VUL-01 | Known access visible; unavailable data marked unknown | Pending | NOT RUN |
| E07-F02 | E07 | S5 | P1 | Local parental filtering | PRIV-01 PRIV-02 VUL-01 | Test blocklist applies; no remote tracking or unsupported app-wide claims | Pending | NOT RUN |
| E07-F03 | E07 | S5 | P2 | Secure browsing and antispam | PRIV-01 PRIV-02 VUL-01 | Unsupported integrations clearly labelled; no banking-browser parity claim | Pending | NOT RUN |
| E07-F04 | E07 | S5 | P1 | Vulnerability inventory | PRIV-01 PRIV-02 VUL-01 | Known test inventory matched; stale feed or unknown version visible | Pending | NOT RUN |
| E07-F05 | E07 | S5 | P2 | Memory/rootkit/exploit assessment | PRIV-01 PRIV-02 VUL-01 | No feature enabled until capability, authorization and independent validation documented | Pending | NOT RUN |
| E08-F01 | E08 | S6 | P1 | Optimizer | SYS-01 SYS-02 SYS-03 | Locked/protected files skipped; changed identity invalidates preview; no registry cleaner | Pending | NOT RUN |
| E08-F02 | E08 | S6 | P1 | Storage and startup | SYS-01 SYS-02 SYS-03 | Actual sizes shown; startup change reversible where supported | Pending | NOT RUN |
| E08-F03 | E08 | S6 | P1 | File shredder | SYS-01 SYS-02 SYS-03 | HDD best-effort verified on disposable fixture; SSD no erasure guarantee | Pending | NOT RUN |
| E08-F04 | E08 | S6 | P1 | Windows Update | SYS-01 SYS-02 SYS-03 | Actual WUA results; policy denied/reboot pending handled; no forced restart | Pending | NOT RUN |
| E08-F05 | E08 | S6 | P1 | Driver inventory and update | SYS-01 SYS-02 SYS-03 | Publisher/version shown; signed applicable package only; failure and reboot state reported | Pending | NOT RUN |
| E09-F01 | E09 | S7 | P1 | Activity and notifications | OPS-01 REL-01 | Actual events correlated; no promotional popups; pagination works | Pending | NOT RUN |
| E09-F02 | E09 | S7 | P1 | Settings and policy | OPS-01 REL-01 | Conflict and invalid value handled; defaults documented | Pending | NOT RUN |
| E09-F03 | E09 | S7 | P0 | Supply chain and release | OPS-01 REL-01 | Clean VM install/upgrade/uninstall; signatures validated; no orphan own rules | Pending | NOT RUN |
| E09-F04 | E09 | S7 | P0 | Independent assurance | OPS-01 REL-01 | Standalone claim blocked until approved evidence; no test-only parity claim | Pending | NOT RUN |

## Sprint 0 foundation requirements

| Feature ID | Sprint | Priority | Dependency | Acceptance | Test ID | Evidence | Status |
|---|---|---|---|---|---|---|---|
| FND-01 | S0 | P0 | None | Constitution, product baseline, persona/scope, MVP, roadmap, DoR/DoD, unique feature IDs, and canonical authority are reviewable. | TC-FND-01 | Revision 03 docs | NOT RUN |
| FND-02 | S0 | P0 | FND-01 | C4, deployment, data, IPC, threat boundaries, and ADR review resolve conflicts and label unimplemented behavior. | TC-FND-02 | Revision 03 architecture review | NOT RUN |
| FND-03 | S0 | P0 | FND-01 | Competitor evidence, UX findings, IA, sitemap, journeys, user flows, and complete planned screen inventory exist. | TC-FND-03 | Revision 03 research/design docs | NOT RUN |
| FND-04 | S0 | P0 | FND-03 | Editable low-fi frames cover all planned screens; MVP designs and clickable journeys have exports and visual/accessibility review. | TC-FND-04 | FigCraft source and exports | NOT RUN |
| FND-05 | S0 | P0 | FND-01, FND-02, FND-04 | Minimal Windows Tauri shell builds; typed read-only phase/status is truthful; navigation/theme/local preference work; no scanner/service privilege exists. | TC-FND-05 | Build and browser evidence | NOT RUN |
| FND-06 | S0 | P0 | FND-05 | Lockfiles, CI, script inventory, test/security strategy, and revision evidence are present; commands report actual result/status. | TC-FND-06 | Revision 03 toolchain/evidence | NOT RUN |
| FND-07 | S0 | P0 | FND-02 | Core technology and license risks have source-backed feasibility results or explicit prerequisites and status. | TC-FND-07 | Revision 03 feasibility review | NOT RUN |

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
