# Frontend integration

The existing Activity History navigation now displays locally stored Quick Scan reports. Each entry shows its mode, local timestamp, stored terminal status, and actual scanned/skipped/detection/error counters. The list never converts zero detections into a Clean claim.

The screen supports an actual loading state, empty state with a Quick Scan action, recoverable list/detail errors, selected persisted report details, browser-preview unavailable copy, and bounded Previous/Next controls. Full report JSON loads only after an entry is opened.

Runtime health and `get_last_scan` now hydrate independently. A history storage failure no longer changes a successful runtime-health response into `Backend disconnected`. The existing light/dark tokens, focus ring, reduced-motion rules, and compact card style remain in use.

The app was run from the release build on Windows and the native Activity History screen displayed the empty SQLite result. Non-empty content and report-detail rendering were not exercised in the native app.
