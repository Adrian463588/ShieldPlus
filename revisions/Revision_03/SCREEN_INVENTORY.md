# Screen inventory

All screens have editable low-fidelity frames in [the native FigCraft file](wireframes/ShieldPlus_Sprint_0.figcraft). The desktop shell provides clickable route navigation. High-fidelity content is implemented for Overview, scan scope/progress/results previews, and Settings; other pages intentionally show truthful low-fidelity capability states.

| # | Screen | Feature / target | Fidelity | Main state and alternative coverage |
|---:|---|---|---|---|
| 1 | Welcome and readiness | E00 / S1 | High | Idle, continue, leave; permissions described but not requested in S0 |
| 2 | Security overview | E00 / S1 | High | Unknown source, disconnected/browser preview, recovery link |
| 3 | Protection / antivirus overview | E00 / S1 | Low | Unsupported, degraded, per-capability source/freshness |
| 4 | Quick scan | E01 / S1 | High | Scope review, permission denial, unavailable engine, cancel before start |
| 5 | Full system scan | E01 / S1 | Low | Volume coverage, exclusions, access-denied alternatives |
| 6 | Custom scan | E01 / S1 | Low | Invalid/stale path, permission request, exact scope confirmation |
| 7 | USB / external devices | E04 / S2 | Low | Device absent, mount pending, unsupported, removal/cancel |
| 8 | Scan progress | E01 / S1 | High | Loading/indeterminate, cancel, partial/error; no fake progress in S0 |
| 9 | Scan results | E01 / S1 | High | Empty, partial, complete, stale data, no-engine Unknown |
| 10 | Real-time protection | E04/E06 / S2/S4 | Low | Unsupported vs user-mode monitoring vs signed driver gate |
| 11 | Quarantine | E02 / S1 | High | Empty, loading/error, stale preview, restore/delete confirmation |
| 12 | Exclusions | E02 / S1 | Low | Empty, scoped path, conflict, validation error |
| 13 | Firewall | E05 / S3 | Low | Unsupported, permission denied, rollback/failure |
| 14 | Application rules | E05 / S3 | Low | Unknown process identity, pending apply, failed/rolled back |
| 15 | Network monitoring | E05 / S3 | Low | Offline, unknown identity, empty, stale source |
| 16 | Web / anti-phishing | E05/E07 / S3/S5 | Low | Extension absent, unsupported URL path, offline feed |
| 17 | Ransomware / behavioral protection | E06 / S4 | Low | Degraded, confidence/source, no blanket process kill |
| 18 | Privacy protection | E07 / S5 | Low | Supported signal vs unavailable telemetry, permission refusal |
| 19 | Vulnerability assessment | E07 / S5 | Low | Empty inventory, stale feed, unknown version |
| 20 | System optimizer | E08 / S6 | Low | Preview, protected item skipped, stale preview, cancel |
| 21 | File shredder | E08 / S6 | Low | Exact target, explicit irreversible confirmation, failure/media caveat |
| 22 | Startup manager | E08 / S6 | Low | Empty/loading, publisher unknown, reversible pending/error |
| 23 | Windows Update | E08 / S6 | Low | Offline, policy denied, reboot pending, consent |
| 24 | Driver update | E08 / S6 | Low | Signature/publisher review, unsupported, reboot/failure |
| 25 | ShieldPlus update manager | E03 / S1 | Low | Offline, stale generation, invalid signature, rollback |
| 26 | Notifications | E09 / S7 | Low | Empty, loading, error, permission denied, deduplicated history |
| 27 | Activity history | E09 / S7 | Low | Empty, paginated, export redaction/error |
| 28 | Settings | E09 / S1–7 | High | System/light/dark, pending/save failure, policy conflict |
| 29 | System tray / security notifications | E00/E09 / S1/S7 | Low | Not running, disconnected, permission, reduced notification state |

## Shared state matrix

| State | UI requirement | Example screen |
|---|---|---|
| Loading | Skeleton preserves layout; label what source is being read | Dashboard, scan list |
| Empty | Explain why and give a safe next action | Quarantine, activity, notifications |
| Error | Plain-language cause, recovery, retained data | Update manager, settings save |
| Offline | Show source age and local behavior | Signature update, web feed |
| Degraded/Unknown | Explain coverage gap and downstream impact | Dashboard, scan results |
| Permission denied | Preserve task; offer retry/cancel; no privileged fallback | Custom scan, Windows Update |
| Pending | Identify requested change, owner and cancellation where safe | Firewall rule, setting |
| Success | Only after observing durable actual result | Future scan/update action |
| Destructive confirmation | Exact target, consequence, reversible status | Quarantine delete, shredder |

