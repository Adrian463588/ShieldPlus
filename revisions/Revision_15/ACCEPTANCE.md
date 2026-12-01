# Sprint 12 continuation acceptance

The [Revision 14 acceptance index](../Revision_14/ACCEPTANCE.md) covers the cross-sprint requirements. This table records the current deltas. [Windows test results](TEST_RESULTS.md).

| Requirement | Status | Evidence and remaining scope |
|---|---|---|
| E12-F02 Integrity | NOT RUN | The Windows fixture test passed persistent approval, stale approval refusal, an edited file, reread and unreadable-data recovery using current-user DPAPI. Background monitoring and independent review remain open. |
| E13-F01 Cleanup | NOT RUN | The named-pipe fixture verified a six-byte preview, deletion of only the approved unchanged three-byte file, preservation of the edited file and refusal of replay. Windows handle tests verified locked-file refusal. Expanded cache and Recycle Bin scope remain open. |
| E13-F06 Safety | NOT RUN | Existing frontend preview and apply paths are reused. Host-wide cleanup and application updates require their applicable gates. |
| E14-F01 UI | NOT RUN | The assistant fit three native WebView2 viewport sizes and returned keyboard focus. Windows DPI and assistive technology coverage remain open. |
| E14-F02 Regression | NOT RUN | Local Windows workspace, live ClamAV, frontend and native desktop checks passed. Full G1–G9 and native feature acceptance remain open. |
| E14-F03 Security | BLOCKED | Standard local execution and race checks are covered. Independent assurance and production signing approval remain open. |
| E14-F04 Performance | NOT RUN | Desktop and service idle measurements and single-run Ollama latency are available. Full concurrent workload and hardware matrix coverage remain open. |
| E14-F05 Product installer | BLOCKED | The unsigned 0.1.0-alpha.2 candidate passed clean install, upgrade, manual rollback and uninstall on a hosted Windows runner. Both data fixtures survived. Production binaries require Authenticode approval and signing. [Lifecycle evidence](https://github.com/Adrian463588/ShieldPlus/actions/runs/46735005465/job/142956363529). |
| E14-F06 Evidence | BLOCKED | Generated SPDX 2.3 inventory of 673 Cargo and npm entries with unique identifiers. The release script emits artifact and resource hashes locally. Production release approval remains open. |

Ollama downloads, live cloud enrollment, background integrity monitoring, detection correlation and the full native feature and performance matrices retain their Revision 14 gates.
