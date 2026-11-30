# Sprint 1 handoff

## Stop point

Stop at the Sprint 0 foundation review gate. No production antivirus implementation is started by this handoff. Obtain product-owner and independent security review of the concrete artifacts before authorizing service/engine work.

## Recommended sequence

| Order | Feature / ID | Dependency | Acceptance focus |
|---:|---|---|---|
| 1 | Windows service lifecycle spike / FND-07 | Owner authorizes disposable VM | Service identity, ACL, start/stop/recovery, upgrade/uninstall; UI disconnect remains Unknown |
| 2 | E00-F01 onboarding/readiness | Service identity and supported capability report | Setup cancellation safe; unavailable engine shown degraded; no forced permission |
| 3 | E00-F02 health dashboard | Health contract and actual service source | Disconnect service; dashboard Unknown, never green; source/freshness visible |
| 4 | E01-F01 / E01-F06 scan job contract | Service auth, validated path handles, job state model | Scope confirmation, measured counters, cancellation, immutable terminal result |
| 5 | E01-F05 engine adapter spike | Licensing review; worker boundary; exact pinned versions | Benign fixture, required-engine coverage, timeout Unknown; isolated process only |
| 6 | E02-F01 quarantine transaction | Approved schema migration, vault ACL, journal recovery | Hash check, crash reconciliation, no executable vault access |
| 7 | E02-F02 restore/delete | Quarantine transaction and auth model | Collision handling, explicit confirmation, stale preview rejection |
| 8 | E03-F01/F02 update generation | Source terms, verified manifest, rollback design | Offline retains last-known-good; reject tamper, downgrade, invalid signature |

## Sprint 1 non-goals until review

No live malware, production on-access driver, WFP rule mutation, Windows Update install, driver update, destructive cleanup, public release, publish, push, merge, or standalone antivirus claim. Do not disable Defender, Secure Boot, HVCI, UAC, or Windows Firewall.

## Open blockers

- Product-owner approval of proposed constitution and priority/MVP boundary.
- OpenSpec CLI unavailable; validate the authored delta when approved CLI is available.
- Independent review of service caller authentication, ACLs, and threat model.
- Actual Tauri runtime IPC/window smoke and native WebDriver.
- Local cargo-audit/cargo-deny executions and CI run.
- Engine/license/packaging study and authorized Windows VM for native integrations.
- No remote is configured; no push or PR exists.

