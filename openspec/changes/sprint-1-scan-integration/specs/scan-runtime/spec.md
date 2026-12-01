# Scan runtime requirements

## Requirements

### Requirement: Runtime status reports actual engine readiness

The desktop must report the installed engine, signature freshness, active YARA rule generation, and Windows Service connection separately. Missing, stale, or disconnected components must not be displayed as healthy.

#### Scenario: ClamAV executable exists but definitions are stale

- Given ClamAV can be launched
- And the active signature database is older than the allowed freshness window
- When the desktop requests runtime status
- Then ClamAV is shown as stale/degraded
- And overall protection is not `Clean` or healthy.

### Requirement: Clean verdict requires complete coverage

The scanner must report `Clean` only when ClamAV and YARA-X both complete using valid current generations, with no skipped or failed file.

#### Scenario: YARA-X rules are unavailable

- Given ClamAV reports no detection
- And no verified YARA-X rule generation is active
- When the scan is aggregated
- Then the verdict is `Unknown` and coverage identifies the unavailable engine.

### Requirement: Quick Scan uses real backend outcomes

Quick Scan must inspect the defined risk locations using the installed engine, persist actual counters/results, and stream measured progress. Unsupported scope, inaccessible files, or engine failures must remain visible.

#### Scenario: A file is skipped

- Given an item is inaccessible or exceeds a configured scan limit
- When Quick Scan completes
- Then the item is counted as skipped/error
- And the overall verdict is not `Clean`.

#### Scenario: ClamAV returns a limit alert

- Given ClamAV emits a `Heuristics.Limits.Exceeded` alert with a limit-specific suffix
- When the adapter processes the scan output
- Then the file contributes to skipped coverage without creating a malware finding.

#### Scenario: The diagnostic stream reports an error or warning

- Given the ClamAV scan stream contains a global error or warning
- When the adapter calculates coverage
- Then it retains the diagnostic as an error or skip without a file path
- And a detection exit with no recognized detection or skip cannot produce a clean report.

### Requirement: Persisted Quick Scan history is browsable

The desktop must expose a bounded, newest-first page of terminal Quick Scan metadata from the local SQLite store and retrieve a selected report by its saved job ID. History metadata must include stored status and actual counters. A detection count of zero must not be presented as a clean verdict. An unavailable history store must remain distinct from a failed runtime-health request.

#### Scenario: History has more than one page

- Given more terminal Quick Scan reports exist than the fixed page limit
- When the desktop requests a page
- Then the backend returns no more than the fixed page limit
- And entries are ordered newest-first with a stable tie-break
- And `hasMore` reflects whether an additional entry exists.

#### Scenario: A saved report is opened

- Given a history entry returned by the backend
- When the desktop requests its saved job ID
- Then the backend returns that persisted report or `null` if it no longer exists
- And the report is loaded through a parameterized query with a bounded ID input.

#### Scenario: History storage is unavailable

- Given runtime health can be read but scan history cannot
- When the desktop initializes
- Then the backend bridge remains connected
- And the history screen reports a recoverable storage error instead of an empty history.
