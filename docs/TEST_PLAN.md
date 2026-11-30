# Verification plan — all initially NOT RUN
Test on disposable Windows 11 x64 VM snapshots with Defender active and a separate physical USB test machine when authorized. EICAR and AMTSO benign checks; Defender may intercept fixture first: record attribution, use controlled isolated test adapter fixture or approved lab procedure; never globally disable Defender. No live malware on personal PC. Mock tests are useful but not actual protection evidence.

| Gate | Cases | Pass evidence |
|---|---|---|
| G1 scan | real paths, EICAR, benign YARA fixture, locked files, archive limits, cancellation | actual counts, engine attribution, hashes, error states |
| G2 monitoring | create/write/rename, USB hotplug/removal, overflow, service restart, UI close | event timestamps, actual scan jobs, reconciliation |
| G3 network | controlled test server allow/block per app, DNS block, rollback | connection result and rule inventory before/after |
| G4 behavior | benign simulated rapid writes, persistence fixture, high CPU workload | detection confidence, false positives, no data loss |
| G5 utilities | cleanup preview, protected path refusal, HDD/SSD messaging, WUA applicable update | before/after byte counts, signed publisher, actual install result or BLOCKED |
| G6 security | unauthorized IPC, malformed messages, junctions, parser stress, update tamper, replay | negative tests fail safely; raw logs |
| G7 release | installer, upgrade/rollback, uninstall, reboot, HVCI, driver verifier if shipped | clean VM evidence and signing verification |
| G8 UX | real end-to-end states, keyboard, DPI, reduced motion, screen reader | screenshots and accessibility report |
| G9 performance | idle 10 min, quick/full on fixed corpus, concurrent scans, battery profile | CPU/RAM including child engines, throughput, p95 UI/IPC, OS and corpus metadata |
| G10 efficacy | independent lab and benign corpus | detection rate, false-positive rate, scope, comparison methodology; no parity claim until passed |

CI commands (adapt to actual repo): cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace; cargo audit; cargo deny check; frontend typecheck/lint/test/build; tauri build on Windows. Store exact raw command output, commit, environment, timestamp, exit code and evidence path. CI Linux cannot establish Windows kernel functionality. Gate release on actual verified required cases, not test count. Track blocked cases with owner and next evidence needed.

## Sprint 0 foundation scenarios

| Test ID | Scenario | Expected result | Evidence / status |
|---|---|---|---|
| TC-FND-01 | Verify canonical docs, unique IDs, priority, sprint, dependencies, acceptance, DoR/DoD, and MVP boundary. | One product authority; later runtime requirements remain in their planned sprint. | Revision 03 review; NOT RUN |
| TC-FND-02 | Inspect C4, deployment, schema authority, typed IPC, trust boundaries, and ADRs. | UI remains unprivileged; no unsupported integration is reported healthy. | Revision 03 architecture review; NOT RUN |
| TC-FND-03 | Inspect competitor source notes, IA, sitemap, journeys, flows, and screen inventory. | Every planned screen and state maps to a user task and requirement. | Revision 03 UX review; NOT RUN |
| TC-FND-04 | Render editable FigCraft frames and inspect exported images; traverse critical prototype journeys. | No clipping/overlap; statuses are text-labelled; prototype states do not imply scanning or protection. | Revision 03 screenshot evidence; NOT RUN |
| TC-FND-05 | Run Rust formatting, Clippy, contract tests, frontend typecheck/test/build, Tauri Windows build, and browser smoke. | Shell compiles; typed state remains Unknown/Unsupported; navigation/theme work; no privileged operation exists. | Revision 03 test evidence; NOT RUN |
| TC-FND-06 | Inspect manifests/lockfiles, workflow scripts, deny/nextest config, and installed-tool status. | Only verified dependencies are pinned; unavailable tools are identified without success claims. | Revision 03 toolchain/evidence; NOT RUN |
| TC-FND-07 | Review official ClamAV/FreshClam, YARA-X, Windows service, WFP, WUA, minifilter, signing, and licensing sources. | Each technology is labelled feasible, conditional, or blocked; no driver/service enforcement is claimed. | Revision 03 feasibility review; NOT RUN |

Feature IDs in `docs/REQUIREMENTS_TRACEABILITY.md` map to planned `TC-<feature-id>` scenarios. Tests for later-sprint runtime capabilities remain NOT RUN until their required engine, service, fixture, and Windows VM exist.
