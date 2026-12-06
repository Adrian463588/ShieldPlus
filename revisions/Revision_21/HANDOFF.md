# Handoff

The candidate package version is `0.1.0-alpha.8`. Non-signing gates passed on `74bcfeb` (`Foundation CI` `47609830142` and hosted Windows `Release` `47609827173`). Review the [acceptance record](ACCEPTANCE.md) before tagging.

Use the [release runbook](../../docs/RELEASE.md) for a stalled upgrade. Reinstall the published alpha.7 package only after the candidate sidecar has stopped and its installer has removed the executable files. Retain the database and local model storage across both operations.

The release owner needs an approved Windows signing identity before Authenticode publication can be verified. The interactive path should be checked with a running legacy sidecar, and the accessibility matrix requires native scale settings and a screen reader.
