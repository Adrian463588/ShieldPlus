# Sprint 1 local scan integration

## Change

Add the first real scan path to the existing ShieldPlus desktop shell. Product requirements and acceptance IDs remain in `docs/PRD.md`; this change specifies the implementation delta for the first vertical slice only.

## Feature IDs

- E00-F02 — health dashboard
- E01-F01 — Quick Scan
- E01-F05 — multi-engine verdict
- E01-F06 — scan control and report

## Scope

- Probe installed ClamAV and its signature database without treating executable presence as readiness.
- Integrate a pinned YARA-X library behind a scanner module. No production rules are bundled until a reviewed, license-compatible, integrity-verified rule source is approved.
- Persist scan jobs and results locally and expose typed Tauri requests and progress messages.
- Make `Clean` conditional on complete, fresh coverage from every required engine and zero skipped/error files.
- Connect only the Quick Scan path and actual runtime health to the existing UI.

## Exclusions

Full/custom scans, Windows Security Service and authenticated named-pipe IPC, FreshClam update activation, quarantine/restore/delete, signed YARA rule updates, tray/background operation, and installer lifecycle remain outside this first slice. They remain required Sprint 1 work and are not implied complete by this change.
