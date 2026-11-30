# Test and workflow results

## This revision

| Check | Status | Evidence |
|---|---|---|
| `rtk cargo check --workspace --locked` after version alignment | VERIFIED | Local Windows command exited 0 on the corrected dependency metadata. |
| Rust format, Clippy, and workspace tests | VERIFIED | Windows GitHub Actions PR run [46517651218](https://github.com/Adrian463588/ShieldPlus/actions/runs/46517651218), job `rust`, commit `b395cb1416d4c7909070cdcb7fc780cc90c1c12e`; all steps passed. |
| `cargo audit` and `cargo deny check` | VERIFIED | Same Windows `rust` job; both audit steps passed after the explicit SPDX allowlist and local dependency version correction. |
| Frontend audit, typecheck, tests, and production build | VERIFIED | Windows GitHub Actions PR run [46517651218](https://github.com/Adrian463588/ShieldPlus/actions/runs/46517651218), job `desktop`; all steps passed. |
| Tauri Windows build | VERIFIED | Same Windows `desktop` job; `npm run tauri:build` passed. This verifies compilation/build, not native service or security behavior. |
| GitGuardian Security Checks | VERIFIED | PR check in [46517651218](https://github.com/Adrian463588/ShieldPlus/actions/runs/46517651218) passed. |
| Tagged source archive availability | VERIFIED | HTTP `HEAD` to the README ZIP URL returned `200`, content type `application/zip`; GitHub release API reports no uploaded binary assets. |
| Native service, production scanner, USB, monitoring, scheduler, installer acceptance | BLOCKED | Not implemented or accepted; see Revision_05. |

## GitHub Actions initial run

The first PR run failed during the desktop job's `Set up job` step before checkout/build because the `actions/setup-node` pin had a one-character typo. The workflow pin was corrected to the verified v7.1.0 commit `949feb2413d6458794dcd2491c4babbbce0c15c1`. The earlier run is [46514252173](https://github.com/Adrian463588/ShieldPlus/actions/runs/46514252173); the corrected run passed.

The first completed push run passed format, Clippy, tests, `cargo-audit`, npm audit, frontend checks, and Tauri build, but `cargo deny check` found one missing explicit SPDX expression (`Apache-2.0 WITH LLVM-exception`) and three unversioned local path dependencies. The allowlist now includes only that reported expression and local dependencies specify `0.1.0-alpha.1`; deny rules were not weakened. The corrected PR run [46517651218](https://github.com/Adrian463588/ShieldPlus/actions/runs/46517651218) and push run [46517640279](https://github.com/Adrian463588/ShieldPlus/actions/runs/46517640279) both passed `rust` and `desktop` jobs.

## Prior evidence

Revision_05 records Windows local results: Rust formatting, workspace tests, Clippy, Tauri debug/release compilation, frontend typecheck/lint/tests/build passed; 15 Rust tests passed and one environment-dependent ClamAV test was ignored. Those results predate this release metadata change. Native service, continuous monitoring, USB, scheduling, persistence, update, quarantine, and installer acceptance remain NOT RUN or BLOCKED there.
