# Revision 12 — Sprint 2 service lifecycle

Baseline `0a022446d15323100dbf8f60a18e01cd724b7158`, 2026-12-01. Scope covers the service portion of E00-F03 that the E04 epic depends on. Development and CI owner: ShieldPlus maintainers.

- `shieldplus-service.exe` connects to Windows SCM, handles stop and shutdown, and reports process state independently of Tauri.
- The existing runtime status request reads SCM status through query-only access. The dashboard distinguishes absent, stopped, paused, transitioning, running and unreadable service states.
- The CI fixture installs the test service as LocalService in Program Files, sets a restricted service SID, configures one retry after a crash, and removes the registered service and staged binary before exit.

[Plan and test evidence](TEST_RESULTS.md) · [Security review](SECURITY_REVIEW.md) · [Acceptance and handoff](ACCEPTANCE.md)
