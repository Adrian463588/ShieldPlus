# Revision 12 acceptance and handoff

The Sprint 2 product gate remains **BLOCKED**. The service process and SCM observer are a prerequisite for the product service boundary.

| ID or gate | Status | Evidence or dependency |
|---|---|---|
| SCM host build and local checks | VERIFIED | [Test results](TEST_RESULTS.md) |
| E00-F03 lifecycle and accessibility | BLOCKED | CI validates a bounded SCM scenario. Automatic startup through reboot, GUI reconnect, tray and DPI still require Windows 11 lab evidence. |
| E04-F01 filesystem monitoring | BLOCKED | Approved watcher scope, overflow reconciliation and service-owned scan pipeline are pending. |
| E04-F02 removable-device scan | BLOCKED | Stable device identity, service-owned scanner, unplug cancellation and a physical USB fixture are pending. |
| E04-F03 scheduler | BLOCKED | Service-owned SQLite, durable dispatch and clock or restart recovery are pending. |
| E04-F04 resource profiles | BLOCKED | Worker limits and measured background coverage under load are pending. |
| Authenticated IPC, scan ownership and release installer | NOT RUN | These remain part of the Sprint 1 production prerequisites. SCM status provides process information only. |

Next dependency is a narrow authenticated named-pipe endpoint with token-derived user scope. Move job persistence and scan ownership behind that boundary before enabling filesystem, device and scheduler triggers.
