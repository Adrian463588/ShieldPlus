# Revision 21 — Alpha.8 installer lifecycle and Sprint 13 enrichment

6 December 2026 · ShieldPlus release engineering · Baseline `74bcfeb` on PR #20 · S13R-F02, S13R-F04..F11, E09-F03.

This revision adds a Windows installer check for a sidecar that still holds the installed executable, feed expiration enforcement with negative lifecycle tests, Activity `canary`/`integrity` timeline filters, grounded Ollama evidence summaries, and static PE/quarantine/timeline verification. The installer queries Windows Restart Manager before touching installed files or launching a legacy uninstaller. [Restart Manager API](https://learn.microsoft.com/en-us/windows/win32/api/restartmanager/nf-restartmanager-rmgetlist).

| Acceptance | Status | Evidence |
|---|---|---|
| Safe rejection with an active sidecar (`S13R-F02`) | VERIFIED | The local Windows NSIS reproduction and the [hosted Windows release run for `e3687c6`](https://github.com/Adrian463588/ShieldPlus/actions/runs/47621879970) observed exit code 3 and preserved the original service while it was running. |
| Packaged install, upgrade, removal and rollback (`S13R-F02`, `E09-F03`) | VERIFIED | The [latest hosted Windows run](https://github.com/Adrian463588/ShieldPlus/actions/runs/47621879970) installed pinned `alpha.7`, connected to the sidecar pipe, upgraded to `alpha.8`, rolled back to `alpha.7`, and verified clean install and uninstall. SQLite, Ollama, and profile fixtures were retained. The SPDX SBOM contains 672 packages. |
| Feed expiry, tamper & rollback (`S13R-F04`) | VERIFIED | `cargo test --workspace --locked` (`s13r_f04_feed_lifecycle_rejects_expired_tampered_corrupt_and_preserves_active_generation`) verified expired manifests (`expiresAtUnixSeconds`), untrusted keys, broken YARA/JSON staging rejection, and rollback while preserving gen 1. |
| Incident timeline & filters (`S13R-F05`) | VERIFIED | `service_integration` (`s13r_f05_f06_f08_incident_timeline_rebaseline_missing_attribution_and_network_metadata`) + `ActivityView.tsx` `canary`/`integrity` category filters; missing process IDs remain `None`. |
| Static PE & integrity matrix (`S13R-F06`) | VERIFIED | `windows_adapters` (`s13r_f06_static_pe_matrix_handles_signed_unsigned_packed_and_corrupt_safely`) verified signed, unsigned PE64 with `UPX0`, out-of-bounds `e_lfanew`, and bounded truncated section tables without panics, plus explicit rebaseline and missing-file checks. |
| Quarantine tamper & network visibility (`S13R-F08`) | VERIFIED | `scanner_pipeline_tests` (`s13r_f08_quarantine_rejects_vault_tamper_and_recovers_interrupted_journals`) verified payload/header tamper rejection (`VaultCorrupted`), two-way pending-journal crash recovery, and metadata-only `GetNetworkOverview` checks. |
| Grounded AI evidence summaries (`S13R-F11`) | VERIFIED | Nine desktop Rust tests passed on `e3687c6`. Requests that mention the last quick or full scan use the read-only latest report. Explicit cancellation keeps its existing action. The legacy fixture's canary path stays out of the assistant summary. In a native test, the local assistant showed the job ID, actual scan mode, and both engine outcomes from the stored report. |
| Browser UI regression (`S13R-F09`) | VERIFIED | Edge/Playwright navigated all eight routes across four viewports and two themes (64 checks). Each route had a heading, with keyboard focus traversal, no horizontal overflow, and no console or page errors. |
| Native WebView2 smoke (`S13R-F09`) | VERIFIED | In an isolated Windows profile at `efe8731`, keyboard activation and disarm preserved the canary marker. An actual benign scan showed stale ClamAV, clean YARA-X, and an overall unknown verdict. Activity filters appeared in the WebView2 accessibility tree, with no main-content overflow at the three tested emulated pixel ratios. [Activity screenshot](evidence/screenshots/S13R-F09_activity-native-dark_20261206T065343Z.png). |
| Native Windows DPI and screen reader (`S13R-F09`) | NOT RUN | Windows display scaling and assistive technology still need native acceptance. |
| Interactive maintenance wizard | NOT RUN | The early lookup of the registered installation was reviewed. The hosted installer suite exercises silent setup and removal. |
| Signing and publication (`S13R-F10`, `E14-F05`) | BLOCKED | Authenticode signing identity unavailable; `release.yml` intentionally blocks unsigned tag publication. |

The installer checks the selected installation and the registered install path at wizard launch. Finish scans and stop the existing background process before upgrading. Concurrent portable versions that share a profile remain an open compatibility case. [Release runbook](../../docs/RELEASE.md).

Release approval depends on the outstanding checks in this revision and [Sprint 13 acceptance](../Revision_20/ACCEPTANCE.md). Previous revision evidence remains historical.

[Current build and test evidence](RELEASE_EVIDENCE.md)
