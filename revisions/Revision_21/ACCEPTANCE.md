# Revision 21 — Alpha.8 installer lifecycle and Sprint 13 enrichment

6 December 2026 · ShieldPlus release engineering · Baseline `74bcfeb` on PR #20 · S13R-F02, S13R-F04..F11, E09-F03.

This revision adds a Windows installer check for a sidecar that still holds the installed executable, feed expiration enforcement with negative lifecycle tests, Activity `canary`/`integrity` timeline filters, grounded Ollama evidence summaries, and static PE/quarantine/timeline verification. The installer queries Windows Restart Manager before touching installed files or launching a legacy uninstaller. [Restart Manager API](https://learn.microsoft.com/en-us/windows/win32/api/restartmanager/nf-restartmanager-rmgetlist).

| Acceptance | Status | Evidence |
|---|---|---|
| Safe rejection with an active sidecar (`S13R-F02`) | VERIFIED | NSIS file-copy reproduction on Windows 11 Pro build 26300 and [Release run 47609827173](https://github.com/Adrian463588/ShieldPlus/actions/runs/47609827173) exit code 3 refusal while active `alpha.7` / `alpha.8` sidecar remained untouched. |
| Packaged install, upgrade, removal and rollback (`S13R-F02`, `E09-F03`) | VERIFIED | [Release run 47609827173](https://github.com/Adrian463588/ShieldPlus/actions/runs/47609827173) on hosted Windows (`windows-x64`) installed pinned `alpha.7`, verified live pipe IPC, refused active-sidecar overwrite (exit 3), upgraded to `alpha.8`, rolled back to `alpha.7` with SQLite DB/Ollama/profile preservation, and verified clean `alpha.8` install/uninstall plus 672-package SPDX SBOM. |
| Feed expiry, tamper & rollback (`S13R-F04`) | VERIFIED | `cargo test --workspace --locked` (`s13r_f04_feed_lifecycle_rejects_expired_tampered_corrupt_and_preserves_active_generation`) verified expired manifests (`expiresAtUnixSeconds`), untrusted keys, broken YARA/JSON staging rejection, and rollback while preserving gen 1. |
| Incident timeline & filters (`S13R-F05`) | VERIFIED | `service_integration` (`s13r_f05_f06_f08_incident_timeline_rebaseline_missing_attribution_and_network_metadata`) + `ActivityView.tsx` `canary`/`integrity` category filters; missing process IDs remain `None`. |
| Static PE & integrity matrix (`S13R-F06`) | VERIFIED | `windows_adapters` (`s13r_f06_static_pe_matrix_handles_signed_unsigned_packed_and_corrupt_safely`) verified signed, unsigned PE64 with `UPX0`, out-of-bounds `e_lfanew`, and bounded truncated section tables without panics, plus explicit rebaseline and missing-file checks. |
| Quarantine tamper & network visibility (`S13R-F08`) | VERIFIED | `scanner_pipeline_tests` (`s13r_f08_quarantine_rejects_vault_tamper_and_recovers_interrupted_journals`) verified payload/header tamper rejection (`VaultCorrupted`), two-way pending-journal crash recovery, and metadata-only `GetNetworkOverview` checks. |
| Grounded AI evidence summaries (`S13R-F11`) | VERIFIED | `ai_tests` (`s13r_f11_grounded_evidence_explanation_and_no_authority_expansion`) verified EN/ID incident routing to read-only `GetAdvancedSecurityOverview`, record/job ID citations, `Unknown` fallback when absent, and strict confirmation/Cloud boundaries. |
| UI regression (`S13R-F09`) | PARTIAL | Edge/Playwright navigated all 8 routes across 4 viewports (`320x640`, `768x1024`, `1024x768`, `1440x900`) in Light & Dark themes (64 views), confirming headings, keyboard `Tab` focus traversal, 0 horizontal overflow, and 0 console/page errors; native Windows OS DPI scaling and screen-reader acceptance remain open. |
| Signing and publication (`S13R-F10`, `E14-F05`) | BLOCKED | Authenticode signing identity unavailable; `release.yml` intentionally blocks unsigned tag publication. |

The installer checks the selected installation and the registered install path at wizard launch. Finish scans and stop the existing background process before upgrading. The candidate does not arbitrate a shared profile when different portable release folders run concurrently. [Release runbook](../../docs/RELEASE.md).

Release approval depends on the outstanding checks in this revision and [Sprint 13 acceptance](../Revision_20/ACCEPTANCE.md). Previous revision evidence remains historical.
