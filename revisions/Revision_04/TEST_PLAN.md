# Revision 04 test plan

- Contract: detection dominates; stale/missing engine and skipped/error counts never produce `Clean`. Current tests are in `TEST_RESULTS.md`.
- YARA-X: deterministic benign rule compiles/matches in automated tests. Production rules, invalid-generation update, and app wiring need tests.
- ClamAV: use benign fixtures on this host. A known EICAR fixture may run only in an authorized isolated VM. Stale database must remain degraded/Unknown; process errors must preserve issue details.
- Traversal: test inaccessible targets, reparse/junction loops, Unicode and long paths, symlinks, cancellation, output backpressure, timeouts, and safe file boundaries.
- Persistence: migration atomicity, foreign key enforcement, reopen/recovery, retention, and terminal job immutability. No persistence code exists yet.
- IPC/UI: browser unavailable state, native Tauri command/channel, real progress, stale/offline/error states, repeated-start rejection, cancellation, and restart recovery when persistence/service are implemented.
- Security: no shell, arbitrary SQL, privileged action, or file/path upload. Service authentication, quarantine, identity/TOCTOU, and destructive-operation tests remain blocked by missing implementation.
- Performance: idle and active full process-tree CPU/memory/disk, startup, scan throughput, rule compilation, worker contention, and UI responsiveness. Only one idle sample is captured so far.
- Delivery: installer/uninstaller, dependency audit, licensing review, Windows service lifecycle, native UI automation, and disposable-VM regression.

Do not run live malware or update the configured local ClamAV database on this host. EICAR, service, installer, and destructive-operation tests require an authorized disposable Windows VM.
