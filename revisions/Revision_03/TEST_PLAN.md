# Sprint 0 test plan

## Layers and strategy

| Layer | Method | Fixture/environment | Gate |
|---|---|---|---|
| Domain contracts | Rust unit tests for truthful status and serialization | Local Windows/MSVC; no external data | `cargo test --workspace --locked` |
| Rust quality | `cargo fmt`, Clippy with warnings denied | Workspace, locked graph | Every change |
| Frontend logic | Vitest route inventory, invalid routes, unavailable capability states | Node, no DOM | `npm run test` |
| Frontend static/build | ESLint, TypeScript, Vite production build | Locked npm dependencies | Every change |
| Tauri build | `tauri build --no-bundle` | Windows 11 x64, MSVC, WebView2 | Build integration only; no install/driver proof |
| UI journey | Browser automation on loopback | Dashboard → routes → settings theme → empty/degraded states | No real file or network operations |
| Native Windows | Tauri window, service/SCM, Windows APIs, DPI, install/upgrade | Disposable authorized Windows VM | Required before native capability acceptance |
| Security | Dependency advisories/licenses, malformed inputs, authorization, path/race/rollback | Cargo lock, benign isolated fixtures | Per `docs/SECURITY.md`; no live malware on personal host |
| Performance | Startup, idle CPU/RAM, scan overhead, DB growth, bounded queue | Reproducible clean Windows VM; real workload | No benchmark until implementation exists |
| UAT | First-run, scan scope, Unknown/degraded wording, recovery, keyboard/scale | Windows VM, representative users | Before S1 acceptance |

## Negative and regression cases

- Missing Tauri IPC or service → browser preview/Unknown, not Healthy.
- Unknown route → dashboard fallback; unsupported route remains navigable and labelled.
- Theme storage unavailable → current-session theme still applies; do not claim saved.
- Missing scanner, stale signatures, timeout, access denied, partial coverage, service disconnect → no Clean verdict.
- Stale preview, invalid path, caller identity mismatch, quarantine collision, malformed IPC, overflow → reject safely, retain data, record a reason.
- Network/WFP policy rollback → preserve unrelated firewall rules.
- Update failure/offline/downgrade/invalid signature → preserve last-known-good generation.
- User cancellation, device removal, reboot/DST, process termination → deterministic partial/recovery state.

## Traceability

Foundation checks TC-FND-01–TC-FND-07 are in [`docs/TEST_PLAN.md`](../../docs/TEST_PLAN.md); product test IDs remain in [`docs/REQUIREMENTS_TRACEABILITY.md`](../../docs/REQUIREMENTS_TRACEABILITY.md). Sprint 0 test passes do not satisfy S1–S7 runtime acceptance IDs.

