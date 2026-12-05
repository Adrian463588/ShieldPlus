## ADDED Requirements

### Requirement: Scan evidence retains provenance

The report SHALL present the outcome, scanner version or rule generation available at scan time. The displayed verdict SHALL keep incomplete coverage explicit.

#### Scenario: Mixed coverage

- **WHEN** a report records stale or unavailable checks
- **THEN** the report shows each outcome and identifies absent provenance without implying complete coverage.

#### Scenario: Out-of-order observation

- **WHEN** a delayed observation matches an existing correlation
- **THEN** the first timestamp moves back if needed and the latest observation remains intact.

### Requirement: Canary changes produce one alert without remediation

The service SHALL use a unique harmless marker and SHALL preserve unrelated monitoring and files. A marker change SHALL record at most one alert per activation. Disarming SHALL stop observation and leave files in place.

#### Scenario: Alert-only on Windows

- **WHEN** an authorized user arms a marker and Windows reports a change during monitoring
- **THEN** the service records the event once, keeps the changed file, and does not scan other files solely because they share the marker folder.

#### Scenario: Inactive marker

- **WHEN** the user disarms a marker or monitoring is disabled
- **THEN** subsequent changes do not produce canary alerts.
