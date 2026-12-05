# Acceptance and handoff

IDs below follow the numbering in the attachment under the `S13R` prefix. [Baseline CI](https://github.com/Adrian463588/ShieldPlus/actions/runs/47508877725).

| Acceptance | State | Evidence or remaining work |
|---|---|---|
| S13R-F01 References | VERIFIED | Nine pinned dispositions or an explicit 404. [Audit](REPOSITORY_AUDIT.md). |
| S13R-F02 Preservation | NOT RUN | 68 workspace tests passed locally. The live upgrade with a running alpha.7 sidecar remains open. |
| S13R-F03 Scan evidence | VERIFIED | The selected slice reports real engine outcomes and recorded generations. Tests covered out-of-order SQLite observations and incomplete report states. |
| S13R-F04 Feed lifecycle | NOT RUN | Existing updater retained. Complete malformed and rollback matrix remains open. |
| S13R-F05 Investigation | NOT RUN | Existing local Activity and correlation retained. Incident timeline expansion deferred by the two-slice budget. |
| S13R-F06 Static and integrity | NOT RUN | Existing PE inspector and integrity baselines retained. Full fixture matrix remains open. |
| S13R-F07 Canary | VERIFIED | A real Windows watcher latched one benign change through an isolated service. Tests verified non-overwrite, disarm, preserved alert history, missing markers and the settings route that stops monitoring. This slice covers Windows change notifications. |
| S13R-F08 Quarantine and network | NOT RUN | Existing operations retained. Expanded matrix remains open. |
| S13R-F09 UI integration | NOT RUN | FigCraft light and dark prototype reviewed. Native WebView2 showed real canary and scan evidence states. Full Windows DPI and assistive technology checks remain open. |
| S13R-F10 Release | BLOCKED | The local unsigned installer and portable bundle passed hash verification. Authenticode signing, live upgrade and release approval remain open. [Release evidence](RELEASE_EVIDENCE.md). |
| S13R-F11 Ollama evidence | NOT RUN | Existing tool permissions and local assistant retained. Incident explanation deferred with S13R-F05. |

The .7 and .8 local-session pipes are versioned. Both sidecars use the same persistent application data directory. Validate the old writer has exited before launching the upgraded candidate against that profile. Roll back in an isolated Windows test environment by stopping the candidate and reinstalling the published alpha.7 package. Keep the application's database and fixture files during rollback.

## Test record

Windows 11 Pro x64 build 26300. Rust `cargo 1.100.0`. `cargo test --workspace --locked` exited 0 with 68 passing and five opt-in tests skipped. After Clippy required splitting the canary scenario, both split tests and strict workspace Clippy passed. The red tests reproduced an overwritten user fixture and a wrong first-seen timestamp. The green tests covered both and exercised real Windows named pipes and change notifications using disposable folders. The four local ClamAV opt-in tests passed separately in 56.09 s with the installed ClamAV 1.5.3 and benign fixtures.

Hosted Windows CI passed at `287e60c`, including strict Clippy, the workspace tests, the isolated SCM lifecycle and recovery test, the desktop foundation install and uninstall, and dependency policy. Cargo audit retained the existing allowed unmaintained-dependency warning for `chrono`. Cargo deny passed advisories, bans, licenses and sources. [Windows CI](https://github.com/Adrian463588/ShieldPlus/actions/runs/47530995323). [Advisory](https://rustsec.org/advisories/RUSTSEC-2026-0543).

Frontend typecheck, ESLint, Vite build and Vitest exited 0. All ten frontend tests passed. The desktop job's npm audit threshold is high. The full audit reported one inherited low-severity `minimatch` advisory in development tooling. The production-only audit reported zero vulnerabilities. [Advisory](https://github.com/advisories/GHSA-3924-r96c-gp9w).

The native debug app ran in an isolated Tauri profile with its own service database. At 1024×768, Enter armed a canary marker and the panel showed that folder monitoring was off. Disarming retained the marker. At 1366×768, a real scan checked one benign file. The report showed outdated ClamAV 1.5.3 definitions, a YARA-X result with no matches, the recorded rule generation, and incomplete coverage. The dark engine-coverage heading measured 14:1 contrast in WebView2 and the reduced-motion media query was active. Native screenshots are stored locally.

The independent static review identified three changes required for delivery. The patch preserves regular scanning for the configured folder, serializes changes to monitoring and canary settings, and creates markers under a revalidated canonical path with elevated authorization for elevated writes. Existing alert history and missing-marker status are covered in the Windows fixture.
