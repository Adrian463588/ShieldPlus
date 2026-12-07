# Handoff

The candidate package version is `0.1.0-alpha.8`. The automated Windows installer lifecycle passed on `e3687c6`. Review the [acceptance record](ACCEPTANCE.md) before tagging. [Windows Release verification](https://github.com/Adrian463588/ShieldPlus/actions/runs/47621879970).

Use the [release runbook](../../docs/RELEASE.md) for a stalled upgrade. Reinstall the published alpha.7 package only after the candidate sidecar has stopped and its installer has removed the executable files. Retain the database and local model storage across both operations.

The release owner needs an approved Windows signing identity before Authenticode publication can be verified. The interactive path should be checked with a running legacy sidecar, and the accessibility matrix requires native scale settings and a screen reader.
