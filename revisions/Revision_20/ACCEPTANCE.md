# Acceptance and handoff

IDs below follow the numbering in the attachment under the `S13R` prefix. [Baseline CI](https://github.com/Adrian463588/ShieldPlus/actions/runs/47508877725).

| Acceptance | State | Evidence or remaining work |
|---|---|---|
| S13R-F01 References | VERIFIED | Nine pinned dispositions or an explicit 404. [Audit](REPOSITORY_AUDIT.md). |
| S13R-F02 Preservation | NOT RUN | 67 workspace tests passed locally. The live upgrade with a running alpha.7 sidecar remains open. |
| S13R-F03 Scan evidence | VERIFIED | The selected slice reports real engine outcomes and recorded generations. Tests covered out-of-order SQLite observations and incomplete report states. |
| S13R-F04 Feed lifecycle | NOT RUN | Existing updater retained. Complete malformed and rollback matrix remains open. |
| S13R-F05 Investigation | NOT RUN | Existing local Activity and correlation retained. Incident timeline expansion deferred by the two-slice budget. |
| S13R-F06 Static and integrity | NOT RUN | Existing PE inspector and integrity baselines retained. Full fixture matrix remains open. |
| S13R-F07 Canary | VERIFIED | A real Windows watcher latched one benign change through an isolated service. Tests verified non-overwrite, disarm, preserved alert history, missing markers and the settings route that stops monitoring. This slice covers Windows change notifications. |
| S13R-F08 Quarantine and network | NOT RUN | Existing operations retained. Expanded matrix remains open. |
| S13R-F09 UI integration | NOT RUN | FigCraft light and dark prototype reviewed. Final runtime visual and DPI checks pending. |
| S13R-F10 Release | BLOCKED | Authenticode signing, the live upgrade with a running sidecar, and release approval remain open. No eligible current-user signing certificate was found. |
| S13R-F11 Ollama evidence | NOT RUN | Existing tool permissions and local assistant retained. Incident explanation deferred with S13R-F05. |

The .7 and .8 local-session pipes are versioned. Both sidecars use the same persistent application data directory. Validate the old writer has exited before launching the upgraded candidate against that profile. Roll back in an isolated Windows test environment by stopping the candidate and reinstalling the published alpha.7 package. Keep the application's database and fixture files during rollback.

## Test record

Windows 11 Pro x64 build 26300. Rust `cargo 1.100.0`. `cargo test --workspace --locked` exited 0 with 67 passing and five opt-in tests skipped. The red tests reproduced an overwritten user fixture and a wrong first-seen timestamp. The green tests covered both and exercised real Windows named pipes and change notifications using disposable folders.

Frontend typecheck, ESLint, Vite build and Vitest exited 0. All ten frontend tests passed. The default npm audit threshold for the desktop job is high. The audit reported one inherited low-severity `minimatch` advisory in development tooling. [Advisory](https://github.com/advisories/GHSA-3924-r96c-gp9w).

The independent static review identified three changes required for delivery. The patch preserves regular scanning for the configured folder, serializes changes to monitoring and canary settings, and creates markers under a revalidated canonical path with elevated authorization for elevated writes. Existing alert history and missing-marker status are covered in the Windows fixture.
