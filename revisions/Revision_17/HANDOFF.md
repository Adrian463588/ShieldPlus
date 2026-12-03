# Revision 17 — Handoff (`v0.1.0-alpha.5`)

- **Delivered**: Mandatory Windows UAC `requireAdministrator` release manifest, explicit user-SID + admin named-pipe SDDL, `RuntimeStatus.serviceElevated` telemetry, inline Smart-Cache `Running` progress, `4`-scan UI parity & tray auto-start, Firewall invalid/quoted path validation + `InvalidInput`/`Unauthorized` separation + safe profile `Turn on`, and Ollama 17+ model `think: false` / HTTP 400 staged fallback / plain-text bubble recovery.
- **Host Hygiene Performed**: Stopped stale `alpha.2` (`target\release\`) and `alpha.3` (`target\release-alpha3\release\`) tray processes lingering in user session memory and updated `target\release\` with `0.1.0-alpha.5` release binaries alongside `target\release-alpha5\`.
- **Remaining Blockers**: `E14-F05` EV Authenticode code signing stays `BLOCKED` until an EV certificate/HSM is provisioned.
- **Next Gate**: Push `fix/sprint-15-uac-scan-firewall-ai`, open PR to `main`, wait for CI checks (`GitGuardian`, `rust`, `service`, `desktop`, `product-installer`), merge to `main`, push tag `v0.1.0-alpha.5`, and verify live release assets.
