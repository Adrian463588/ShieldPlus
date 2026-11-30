# User flows

## First run and readiness

```mermaid
flowchart TD
  A[Launch] --> B[Welcome: local-first scope]
  B --> C{User continues?}
  C -- No --> D[Exit; no system changes]
  C -- Yes --> E[Overview]
  E --> F[Capability source and freshness]
  F --> G{Production service available?}
  G -- No --> H[Unknown / unsupported with recovery link]
  G -- Yes --> I[Read verified service report]
```

## On-demand scan (future product journey; current prototype routes only)

```mermaid
flowchart TD
  A[Choose quick, full, or custom] --> B[Review exact scope and exclusions]
  B --> C{Access and required engines available?}
  C -- No --> D[Explain permission or coverage gap; do not start]
  C -- Yes --> E[User confirms scan]
  E --> F[Measured progress and cancel]
  F --> G{Complete?}
  G -- No --> H[Partial / Unknown report with errors]
  G -- Yes --> I[Report engines, coverage, findings, skipped items]
  H --> J[Review finding evidence]
  I --> J
  J --> K{Quarantine requested?}
  K -- No --> L[Save local report]
  K -- Yes --> M[Preview exact object and authorization]
  M --> N{User confirms?}
  N -- No --> L
  N -- Yes --> O[Service validates handle and stale preview]
  O --> P[Move transaction; record result]
```

## Alternative/error paths

- Service disconnected → dashboard state becomes Unknown; scan actions are unavailable; Windows Security link remains.
- Engine timeout, signature database stale, or path access denied → report partial/Unknown with per-engine/path details, never Clean.
- Cancel before start → return to scope review; cancel during job → cooperative stop, then immutable partial report.
- Invalid custom path or permission denied → show safe recovery; never execute a shell command or accept caller identity.
- Restore collision or stale quarantine preview → stop, retain quarantine item, show current metadata, ask user to review again.
- Offline update / invalid package → preserve last-known-good generation; show age and recovery; reject unsigned/downgraded bundle.
- Destructive maintenance preview → list exact changes, reversibility, protected paths and media caveats; confirmation is explicit and typed if needed.

## Sprint 0 clickable paths

Welcome → Overview → Quick Scan design → Progress design → Results design → Quarantine empty state. Settings → choose theme → revisit another screen; the theme is local to the app. These routes do not read files, invoke Windows services, or produce security results.

