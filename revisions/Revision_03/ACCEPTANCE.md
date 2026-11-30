# Sprint 0 acceptance record

Status values describe the specific Sprint 0 artifact or check. `VERIFIED` does not imply antivirus efficacy, service operation, driver enforcement, or production readiness. The live matrix is [`docs/ACCEPTANCE_MATRIX.md`](../../docs/ACCEPTANCE_MATRIX.md).

| ID | Acceptance result | Status | Evidence / remaining gate |
|---|---|---|---|
| FND-01 | Canonical docs, scope correction, constitution, IDs, priority/sprint/dependency/acceptance crosswalk reviewed | VERIFIED | PRD, roadmap, `.specify/`, Spec Kit-format files; owner approval pending |
| FND-02 | UI/domain/security boundaries, typed status IPC, schema authority and ADRs documented; no privileged command added | VERIFIED | Source and architecture review; independent security review still required before S1 service work |
| FND-03 | Competitor desk analysis, IA, sitemap, journeys, and all planned screens mapped | VERIFIED | Revision 03 UX documents; desk research only, no user study |
| FND-04 | 29 editable FigCraft frames created/exported; clickable app routes and theme setting implemented | VERIFIED | FigCraft 0.19.0 document audit: score 100, 0 findings, 0 unchecked; browser journey still required if connector test is unavailable |
| FND-05 | Rust/frontend checks and Tauri Windows build | NOT RUN | See logs below; do not mark verified until all relevant commands finish |
| FND-06 | Lockfiles, CI, pinned tools/config and tool inventory recorded | VERIFIED | Cargo/npm manifests, CI and registry metadata; CI itself not run on GitHub |
| FND-07 | Official-source feasibility matrix and native gates recorded | VERIFIED | Documentation review only; SCM, engines, FreshClam, removable media, SQLite migration, WFP, WUA and driver POCs not run |

## Check record

| Command / scenario | Exit | OS | Expected / actual | Evidence |
|---|---:|---|---|---|
| FigCraft CLI `run` for 29 frames, then `design.audit` | 0 | Windows 11 x64 | Expected 29 editable frames, no findings / actual 29 frames, score 100, no findings or unchecked rules | `wireframes/ShieldPlus_Sprint_0.figcraft`; `evidence/screenshots/figcraft/` |
| `npm ci` | 0 | Windows 11 x64 | Locked dependency install / 217 packages audited, 0 vulnerabilities | `evidence/raw-logs/npm-ci.txt` |
| `npm run lint` | 0 | Windows 11 x64 | Lint clean / result pending log capture | `evidence/test-results/` |
| `npm run typecheck` | 0 | Windows 11 x64 | TypeScript clean / result pending log capture | `evidence/test-results/` |
| `npm run test` | 0 | Windows 11 x64 | Route/state tests pass / 1 file, 3 tests pass | `evidence/test-results/` |
| `npm run build` | 0 | Windows 11 x64 | Vite build / 19 modules transformed; JS 236.72 kB (73.33 kB gzip) | `evidence/test-results/` |
| `cargo fmt --all -- --check` | 1 then fixed | Windows 11 x64 | Formatting clean / initial standard rustfmt diffs applied; final rerun pending | `evidence/test-results/` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | Windows 11 x64 | No warnings / pass after icon resource generated | `evidence/raw-logs/` |
| `cargo test --workspace --locked` | pending | Windows 11 x64 | Workspace tests pass / command still running at report draft | `evidence/raw-logs/` |
| `npm run tauri:build` | pending | Windows 11 x64 | Tauri app compiles / not yet run | `evidence/raw-logs/` |
| Browser responsive/keyboard smoke | pending | Browser or native WebView | Flows and 320–1440 px layouts | `evidence/screenshots/app/` |
| `cargo audit`, `cargo deny check` | pending | Windows 11 x64 | Advisory/license checks | `evidence/test-results/`; tool versions pinned in CI |

## Acceptance boundary

User-owner review, independent security review, GitHub CI execution, native Tauri window interaction, accessibility inspection, native service/driver tests, and production engine efficacy are separate gates. Sprint 0 does not pass them by implication.

