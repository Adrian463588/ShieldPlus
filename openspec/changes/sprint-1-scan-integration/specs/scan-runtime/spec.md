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
