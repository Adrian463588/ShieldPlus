# Sprint 12 continuation acceptance

Revision 14 remains the cross-sprint requirement index. This table records the deltas.

| Requirement | Status | Evidence and remaining scope |
|---|---|---|
| E12-F02 Integrity | NOT RUN | The Windows fixture test passed persistent approval, stale approval refusal, an edited file, reread and unreadable-data recovery using current-user DPAPI. Background monitoring and independent review remain open. |
| E13-F01 Cleanup | NOT RUN | The named-pipe fixture verified a six-byte preview, deletion of only the approved unchanged three-byte file, preservation of the edited file and refusal of replay. Windows handle tests verified locked-file refusal. Expanded cache and Recycle Bin scope remain open. |
| E13-F06 Safety | NOT RUN | Existing frontend preview and apply paths are reused. Host-wide cleanup and application updates require their applicable gates. |
| E14-F02 Regression | NOT RUN | Fresh Windows and frontend regression recorded as it completes. |
| E14-F03 Security | BLOCKED | Standard local execution and race checks are covered. Independent assurance and production signing approval remain open. |
| E14-F05 Product installer | BLOCKED | The unsigned 0.1.0-alpha.2 NSIS candidate built locally. The dedicated hosted Windows lifecycle job is the evidence source for clean install, upgrade, rollback and uninstall. Production binaries require Authenticode approval and signing. |
| E14-F06 Evidence | BLOCKED | Generated SPDX 2.3 inventory of 673 Cargo and npm entries with unique identifiers. The release script emits artifact and resource hashes locally. Production release approval remains open. |

Ollama downloads, live cloud enrollment, background integrity monitoring, detection correlation and the full native feature and performance matrices retain their Revision 14 gates.
