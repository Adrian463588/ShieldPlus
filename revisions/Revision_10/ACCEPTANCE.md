# Revision 10 acceptance

| Gate | Status | Evidence |
|---|---|---|
| Actual ClamAV scans a benign fixture | VERIFIED | Ignored runtime integration test, 1 passed. |
| FreshClam obtains and validates a real database | VERIFIED | Isolated direct FreshClam 1.5.3 run; generations 63/28197/339. This is not app update-manager acceptance. |
| Native Quick Scan invokes ClamAV on isolated targets | VERIFIED | [E01-F01 smoke](evidence/test-results/E01-F01_TC-E01-F01_2026-12-01T005819Z.md). |
| Scan job appears in SQLite and UI report matches | VERIFIED | Isolated DB query and native report agree on status and counters. |
| E01-F01 full Quick Scan acceptance | NOT RUN | Not every supported target fixture, error path, cancellation path, or service-owned IPC path was tested. |
| E01-F05 multi-engine verdict acceptance | BLOCKED | YARA-X production rule bundle unavailable; EICAR/YARA detection criteria not exercised. UI correctly reports Unknown. |
| E01-F06 complete control/report acceptance | NOT RUN | This smoke does not exercise cancellation, terminal immutability, failure recovery, or service-owned storage. |
| Sprint 1 acceptance | BLOCKED | Windows Security Service, authenticated service IPC, YARA-X runtime, update-manager activation, full/custom scans, quarantine/restore, exclusions, and other P0 gates remain unmet or unverified. |
| Sprint 2 acceptance | BLOCKED | Continuous monitoring, USB device detection/auto-scan, scheduling, independent service lifecycle/recovery, and reconnection remain unmet or unverified. |
| Sprint 3–7 entry | BLOCKED | Sprint pack requires accepted prior sprints; no later sprint implementation is authorized by this evidence. |

This revision accepts only its evidence slice. It does not accept Sprint 1 or Sprint 2 and does not claim complete or certified antivirus protection.
