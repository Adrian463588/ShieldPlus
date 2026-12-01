# Cross-sprint requirement traceability

This is a planning index. Current evidence and acceptance status live in the [canonical traceability matrix](../REQUIREMENTS_TRACEABILITY.md).

| Sprint | IDs | Plan and evidence |
|---|---|---|
| 0 | FND-01–FND-07, foundation portions of E00-F01–E00-F03 | [Sprint 0](Sprint_00/PRD_SPRINT_00.md) · [FND acceptance](../ACCEPTANCE_MATRIX.md#sprint-0-foundation-acceptance) |
| 1 | E01-F01–E01-F06, E02-F01–E02-F03, E03-F01–E03-F04 | [Sprint 1](Sprint_01/PRD_SPRINT_01.md) · [current feature status](../REQUIREMENTS_TRACEABILITY.md) |
| 2 | E04-F01–E04-F04 | [Sprint 2](Sprint_02/PRD_SPRINT_02.md) · [current feature status](../REQUIREMENTS_TRACEABILITY.md) |

E00-F01–E00-F03 retain their canonical runtime gates. The early sprint pack also uses those IDs for design and scaffold work in Sprint 0.

## Planned Sprint 3–7 requirements

| Sprint | ID | Feature | Priority | Baseline acceptance | Status | Evidence |
|---|---|---|---|---|---|---|
| 3 | E05-F01 | Application firewall | P0 | Controlled endpoint confirms real enforcement; own-rule rollback preserves other rules | NOT RUN | Pending |
| 3 | E05-F02 | Network monitor | P0 | Unknown identity labelled unknown; no packet payload collection by default | NOT RUN | Pending |
| 3 | E05-F03 | DNS protection | P0 | Test domain blocked; resolver failure visible; DoH limitations disclosed | NOT RUN | Pending |
| 3 | E05-F04 | Browser protection | P0 | Test URL path blocked where supported; extension disconnected state visible; no TLS MITM | NOT RUN | Pending |
| 4 | E06-F01 | Ransomware monitoring | P1 | Benign simulator in isolated VM triggers evidence; no blanket process kill | NOT RUN | Pending |
| 4 | E06-F02 | Cryptomining and persistence | P1 | Benign workloads assessed for false positives; heuristic not definite malware | NOT RUN | Pending |
| 4 | E06-F03 | Native on-access RTP | P2 | Signed production-compatible driver, HVCI, I/O stress, timeout/recovery tests; otherwise BLOCKED | NOT RUN | Pending |
| 4 | E06-F04 | Remediation | P1 | Test restore only verified backup; never promise universal ransomware recovery | NOT RUN | Pending |
| 5 | E07-F01 | Camera/mic privacy | P1 | Known access visible; unavailable data marked unknown | NOT RUN | Pending |
| 5 | E07-F02 | Local parental filtering | P1 | Test blocklist applies; no remote tracking or unsupported app-wide claims | NOT RUN | Pending |
| 5 | E07-F03 | Secure browsing and antispam | P2 | Unsupported integrations clearly labelled; no banking-browser parity claim | NOT RUN | Pending |
| 5 | E07-F04 | Vulnerability inventory | P1 | Known test inventory matched; stale feed or unknown version visible | NOT RUN | Pending |
| 5 | E07-F05 | Memory/rootkit/exploit assessment | P2 | No feature enabled until capability, authorization and independent validation documented | NOT RUN | Pending |
| 6 | E08-F01 | Optimizer | P1 | Locked/protected files skipped; changed identity invalidates preview; no registry cleaner | NOT RUN | Pending |
| 6 | E08-F02 | Storage and startup | P1 | Actual sizes shown; startup change reversible where supported | NOT RUN | Pending |
| 6 | E08-F03 | File shredder | P1 | HDD best-effort verified on disposable fixture; SSD no erasure guarantee | NOT RUN | Pending |
| 6 | E08-F04 | Windows Update | P1 | Actual WUA results; policy denied/reboot pending handled; no forced restart | NOT RUN | Pending |
| 6 | E08-F05 | Driver inventory and update | P1 | Publisher/version shown; signed applicable package only; failure and reboot state reported | NOT RUN | Pending |
| 7 | E09-F01 | Activity and notifications | P1 | Actual events correlated; no promotional popups; pagination works | NOT RUN | Pending |
| 7 | E09-F02 | Settings and policy | P1 | Conflict and invalid value handled; defaults documented | NOT RUN | Pending |
| 7 | E09-F03 | Supply chain and release | P0 | Clean VM install/upgrade/uninstall; signatures validated; no orphan own rules | NOT RUN | Pending |
| 7 | E09-F04 | Independent assurance | P0 | Standalone claim blocked until approved evidence; no test-only parity claim | NOT RUN | Pending |
