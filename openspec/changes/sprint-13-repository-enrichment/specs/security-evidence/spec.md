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

### Requirement: In-place setup preserves a running installation

Setup and removal SHALL check the installed sidecar before replacing or deleting installed files. A running sidecar SHALL leave the installation and its data intact and return an actionable failure.

#### Scenario: Previous sidecar is active

- **WHEN** setup encounters the running sidecar in the selected installation directory
- **THEN** it stops before changing installed files or registry version information and leaves the other process running.

#### Scenario: Retry after stopping the sidecar

- **WHEN** the sidecar has stopped and setup is retried
- **THEN** installation or removal may proceed while the database, settings and model fixtures remain intact. The previous version can reopen the database after rollback.

### Requirement: The assistant separates scan history from scan actions

The assistant SHALL use a read-only report request when the user references the last quick, full, or custom scan. Explicit cancellation SHALL retain the existing confirmation flow. Canary summaries SHALL use recorded state and SHALL keep legacy local paths in Activity.

#### Scenario: A latest-scan request names a scan type

- **WHEN** the user asks for threats from the last quick scan or a report from the last full scan
- **THEN** the assistant looks up the existing report without proposing a new scan.

#### Scenario: A legacy canary alert stores a full path

- **WHEN** the assistant summarizes a previously recorded alpha.7 canary alert
- **THEN** it reports the recorded change and current canary state without copying the file path to the assistant output.
