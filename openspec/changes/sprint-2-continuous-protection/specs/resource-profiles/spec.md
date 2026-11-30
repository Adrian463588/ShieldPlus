# Background Resource Profiles

Requirement ID: E04-F04 (canonical acceptance in docs/PRD.md).

The service applies an explicit resource profile to noncritical background work. Profiles may limit worker concurrency, lower scan priority, or defer noncritical scheduled work. They must not silently disable required protection, erase scan findings, mark deferred files Clean, or hide reduced coverage. The UI displays the active profile and any resulting delay or coverage reduction based on service state.

Acceptance requires measured behavior on Windows under Balanced, Performance, Battery Saving, and Gaming profiles; actual CPU/disk pressure and queue behavior; confirmation that required monitoring remains enabled; and visible degraded/deferred states. If the service cannot establish monitoring coverage, it reports Unknown/Degraded.
