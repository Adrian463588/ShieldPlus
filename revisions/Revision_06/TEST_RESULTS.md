# Test and workflow results

## This revision

| Check | Status | Evidence |
|---|---|---|
| `rtk cargo check --workspace` after version alignment | VERIFIED | Windows workspace output reported all three local crates and finished the dev profile successfully. Exit code was not separately captured in this record. |
| Cargo formatting, Clippy, and test suite after version alignment | NOT RUN | Await the Windows GitHub Actions PR run. Revision_05 has earlier local results for the previous version metadata. |
| Frontend typecheck, lint, tests, and build after version alignment | NOT RUN | Await the Windows GitHub Actions PR run. |
| cargo-audit, cargo-deny, npm audit | NOT RUN | Not installed locally; workflow execution pending. |
| Native service, scanner, USB, monitor, scheduler, installer acceptance | BLOCKED | Not implemented/accepted; see Revision_05. |

## GitHub Actions initial run

The first PR run failed during the desktop job's `Set up job` step before checkout/build. The raw Actions log reported that it could not resolve `actions/setup-node@2949...`. The configured pin had a one-character typo. The official [setup-node v7.1.0 tag](https://github.com/actions/setup-node/releases/tag/v7.1.0) resolves to commit `949feb2413d6458794dcd2491c4babbbce0c15c1`; the workflow pin was corrected to that SHA. Rerun status: PENDING. See [run 46514252173](https://github.com/Adrian463588/ShieldPlus/actions/runs/46514252173).

## Prior evidence

Revision_05 records Windows local results: Rust formatting, workspace tests, Clippy, Tauri debug/release compilation, frontend typecheck/lint/tests/build passed; 15 Rust tests passed and one environment-dependent ClamAV test was ignored. Those results predate this release metadata change. Native service, continuous monitoring, USB, scheduling, persistence, update, quarantine, and installer acceptance remain NOT RUN or BLOCKED there.
