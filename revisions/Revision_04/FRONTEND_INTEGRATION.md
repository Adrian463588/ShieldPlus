# Frontend integration

Status: **PARTIAL / Sprint 1 gate blocked**.

The existing navigation and design tokens were retained. A centralized typed client invokes `get_runtime_status`, `get_last_scan`, `start_quick_scan`, and `cancel_scan`. Dashboard health uses actual backend engine/service fields. Quick Scan uses a Tauri Channel for measured file counters and displays the actual report, finding and issue details. Quick Scan is disabled when ClamAV is unavailable; a stale engine or absent YARA-X remains visibly incomplete and cannot be shown as clean. Other planned screens report unavailable/not implemented instead of security success.

Native Windows observation: Quick Scan displayed 8 scanned, 0 detected, 0 skipped, 0 errors, with stale ClamAV, YARA-X unavailable, service not implemented, and Unknown/Partial overall. See `evidence/test-results/native-ui-run.md`. No screenshot file was saved; the only screenshot under `evidence/screenshots/` is the FigCraft design-state export, not the live application.

Scan report/history is not persisted across app restart. The commands are local Tauri IPC; there is no authenticated service IPC or reconnect to a background service. Browser-mode mock data was not used to claim backend behavior.

## Screen-to-requirement/backend map

| Existing screen | Requirement ID(s) | Actual backend capability / handler | Status |
|---|---|---|---|
| Welcome and readiness | E00-F01 | Prototype guidance only; no onboarding or installer command. | NOT RUN |
| Dashboard | E00-F02 | `get_runtime_status`, `get_last_scan`; current fields render backend status. | BLOCKED |
| Protection overview | E00-F02, E01-F05 | Shows engine/service readiness from runtime DTO; no production policy controls. | BLOCKED |
| Quick Scan | E01-F01 | `start_quick_scan` and `ScanProgress` Channel; development-configured ClamAV only. | BLOCKED |
| Full System Scan | E01-F02 | No volume discovery or scan handler. | NOT RUN |
| Custom/context scan | E01-F03 | No native picker or selected-path handler. | NOT RUN |
| USB and external devices | E04-F02 | No device monitoring or auto-scan handler. | NOT RUN |
| Scan progress | E01-F06 | Actual Quick Scan counters via Channel; cancel command exists but current-code end-to-end cancellation was not rerun. | BLOCKED |
| Scan results | E01-F06 | Actual `ScanReport`/`get_last_scan`; report is held only in process memory. | BLOCKED |
| Real-time protection | E04-F01, E06-F03 | No file monitor or minifilter; UI explains unsupported boundary. | NOT RUN |
| Quarantine | E02-F01, E02-F02 | Empty presentation only; no file is held or changed. | NOT RUN |
| File exclusions | E02-F03 | No rules repository or exclusion command. | NOT RUN |
| Firewall | E05-F01 | No WFP integration or rule mutation. | NOT RUN |
| Application rules | E05-F01 | No process identity or network policy service. | NOT RUN |
| Network monitor | E05-F02 | No connection collection. | NOT RUN |
| Web protection | E05-F03, E05-F04 | No URL feed or browser integration. | NOT RUN |
| Behavioral protection | E06-F01, E06-F02, E06-F04 | No process monitoring or remediation. | NOT RUN |
| Privacy protection | E07-F01, E07-F02, E07-F03 | No privacy signal or filtering backend. | NOT RUN |
| Vulnerability assessment | E07-F04, E07-F05 | No software inventory or vulnerability feed. | NOT RUN |
| System optimizer | E08-F01 | No cleanup enumeration or operation. | NOT RUN |
| File shredder | E08-F03 | No file deletion operation. | NOT RUN |
| Startup manager | E08-F02 | No startup inventory or changes. | NOT RUN |
| Windows Update | E08-F04 | No WUA integration. | NOT RUN |
| Driver update | E08-F05 | No driver inventory or update operation. | NOT RUN |
| ShieldPlus updates | E03-F01–04, E09-F03 | No engine/rule/application updater. | NOT RUN |
| Notifications | E09-F01 | Empty presentation; no persisted event or delivery backend. | NOT RUN |
| Activity history | E09-F01 | Empty presentation; scan history is not persisted. | NOT RUN |
| Settings | E09-F02 | Local theme preference only, saved in WebView `localStorage`; no backend policy/settings store. | BLOCKED |
| System tray | E00-F03 | No tray integration or background service. | NOT RUN |
