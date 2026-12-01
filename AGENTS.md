# AGENTS.md — ShieldPlus engineering instructions
Revision 02 | Applies to repository root and all descendants unless a narrower instruction adds stricter rules.

## 1. Mission and orientation
Build a local-first open-source Windows 11 x64 security suite with Rust and Tauri v2. Preserve Defender, no VPN or mandatory cloud. Read [PRD](docs/PRD.md), [architecture](docs/ARCHITECTURE.md), [design](docs/DESIGN.md), [security](docs/SECURITY.md), [threat model](docs/THREAT_MODEL.md), active OpenSpec change and nearest AGENTS before edits. The repository now includes a partial desktop shell and development-only Quick Scan slice; treat product capabilities as incomplete until their acceptance evidence exists.

## 2. Commands — execute only when prerequisites exist
Inspect repository state, manifests, lockfiles and installed tools before use. This repository has Cargo and npm lockfiles, Git metadata, and `origin`; work on a task branch and follow §9 for commits and PRs. Verify current tool availability before reporting any check.
```powershell
 rtk git status --short
 rustc --version
 cargo --version
 rtk cargo fmt --all -- --check
 rtk cargo clippy --workspace --all-targets --locked -- -D warnings
 rtk cargo test --workspace --locked
 rtk cargo test -p <actual-crate> --locked <actual-test>
 rtk cargo audit                         # if installed
 rtk cargo deny check                    # if installed
 rtk npm --prefix apps/desktop ci
 rtk npm --prefix apps/desktop run typecheck
 rtk npm --prefix apps/desktop run lint
 rtk npm --prefix apps/desktop run test
 rtk npm --prefix apps/desktop run build
 rtk npm --prefix apps/desktop run tauri:build
```
The package manager is npm. Desktop scripts are `dev`, `typecheck`, `lint`, `test`, `build`, `tauri:dev`, `tauri:build` and `tauri:foundation` for the development installer in [RELEASE](docs/RELEASE.md). A Revision 07 recheck found `cargo-audit`, `cargo-deny`, `cargo-nextest`, `cargo-llvm-cov`, `tauri-driver`, and Edge WebDriver unavailable; the Playwright CLI is present. Rust/Windows runtime acceptance must run on Windows VM/host with authorized fixtures. Browser UI tests do not prove native service/driver operation.

## 3. Project constraints and boundaries
- Rust core, unprivileged Tauri UI (React/TS/Vite), restricted Windows Service, isolated scan worker, SQLite sole writer, ClamAV/FreshClam and YARA-X. Libraries/tools and versions governed by [registry](docs/AGENT_TOOLCHAIN.md).
- Keep domain independent of Win32, Tauri, SQLite. Typed contracts; Windows FFI confined to adapter. Prefer plain functions and structs until trait genuinely needed. No unchecked panic/unwrap on untrusted inputs; every unsafe block documents invariant and review.
- Never disable Defender, UAC, Secure Boot, HVCI or firewall to pass tests. Never ship test-signed drivers. User-mode monitoring is not on-access enforcement. Report Unsupported/Unknown/Degraded truthfully.
- Never execute arbitrary shell/SQL from UI, use unrestricted privileged paths, or trust caller-supplied identity. Authorize every sensitive service operation; validate handles and stale previews.
- Never use live malware on personal host; use benign fixtures/EICAR in isolated authorized VM. Never upload file samples, logs, keys or user paths to external MCP.
- No unrelated edits, secret commits, unapproved publish/push/merge, remote install scripts or unverified dependencies. Preserve existing work; if blocked, record reason and fallback.

## 4. Skills and tools (load only relevant)
| Trigger | Skill / tool |
|---|---|
| Baseline specification | Spec Kit |
| Change governance | OpenSpec |
| Planning/TDD/debugging/review | Superpowers |
| Concision / output | Caveman, RTK AI (retain raw evidence) |
| Simplicity | Ponytail, Karpathy skills; KISS, YAGNI, DRY only proven duplication |
| Multi-agent | Git worktrees, optional Party; underscore_party identity BLOCKED pending exact source |
| Rust / Tauri | Rust Best Practices, Tauri backend, rust-analyzer, Clippy |
| QA | Superpowers TDD, Rust testing, Playwright, native tauri-driver |
| Design / anti AI Slop | UI UX Pro Max, Taste or Impeccable/Unslop, motion skill |
| Wireframes / reference | ArtCraft assets, FigCraft/Figma MCP, Craft Anything CLI |
| Security | Security audit skill, cargo-audit, cargo-deny, threat model |
| MCP | Figma, Playwright, Context7, GitHub, Craft Anything, FigCraft if supported |
Exact upstream, candidate status, permissions and library list: [AGENT_TOOLCHAIN](docs/AGENT_TOOLCHAIN.md). Verify local installation and read SKILL.md before activation; pin reviewed versions. Do not assume every skill installed. Use native CLI fallback when MCP unavailable. No development MCP shipped at runtime.

## 5. Agent operating workflow
1. Read scoped instructions and inspect repository; identify feature IDs, baseline and active revision.
2. State assumptions, dependencies, threat impact, non-goals and owner. Use Spec Kit for baseline only, OpenSpec for deltas, Superpowers for execution. Never create competing specs.
3. Allocate one worktree/branch per feature or independent slice. Integrator owns IPC, schema, migrations, lockfiles and integration; other agents avoid concurrent shared edits.
4. Define acceptance tests before implementation. Implement smallest vertical slice; no empty crates, speculative microservices, generic framework, or duplicate engine. Use Ponytail review after correctness is established, never remove necessary controls.
5. For UI, follow [wireframe workflow](docs/WIREFRAME_WORKFLOW.md), then implement actual states, keyboard focus, skeleton and motion. No fake scanning/protection status.
6. Run targeted tests, then relevant regression, Windows integration, negative and security tests. Keep raw logs and real exit codes; RTK summaries supplementary only. Fix root cause, not test assertions to force pass.
7. Independent review checks scope, threat model, simplicity, accessibility, license and resource budgets. Record findings and residual risk.
8. Update traceability, docs and revision evidence. Commit focused changes only after review; report blocked work and do not archive an unaccepted delta.

## 6. Revision folders and output contract
Use [REVISION_WORKFLOW](docs/REVISION_WORKFLOW.md). Allocate next zero-padded Revision_NN without overwriting previous evidence. Root docs are canonical; revision snapshots are immutable historical evidence, not new competing instructions. Every revision contains overview, scope, feature IDs, plan, tool inventory, evidence, test results, change log, blockers, acceptance and handoff. Save actual screenshots, raw logs and diagrams in revision subfolders. No fabricated artifacts or empty success reports.

## 7. Code style example (illustrative, not existing code)
```rust
fn aggregate(required_complete: bool, detected: bool) -> Verdict {
    if detected { Verdict::Detected }
    else if required_complete { Verdict::Clean }
    else { Verdict::Unknown }
}
```
Real aggregation also records coverage and errors. Avoid premature abstractions, prefer bounded queues and explicit error types. Use consistent feature-based UI and accessible semantic controls. No gratuitous dependencies.

## 8. Definition of done and report
A feature is VERIFIED only with actual evidence, command, exit code, OS, commit, fixture, expected/actual result and review. Status values VERIFIED, FAILED, BLOCKED, NOT RUN. No production claim from mock tests. Report: objective, feature IDs, changed files, tests, evidence links, security impact, resource measurements, residual risks, next action and commit. See [traceability](docs/REQUIREMENTS_TRACEABILITY.md) and [test plan](docs/TEST_PLAN.md).

## 9. GitHub commit, push, and merge policy
The repository owner authorizes the agent to complete the GitHub delivery flow for finished ShieldPlus tasks. For each task that reaches its verification gate:
1. Review the diff and staged file list for unrelated changes, generated artifacts, secrets, private paths, and local evidence.
2. Create a focused commit on a task branch using the repository's commit conventions.
3. Push that branch to `origin` and open a pull request to `main` with requirement IDs, actual verification results, and known limitations.
4. Wait for applicable CI and security checks. Merge the pull request only when required checks pass and its acceptance criteria are met; use the repository's configured merge method and delete the merged branch.
5. Confirm the merge commit is on `main`, the local worktree reflects the result, and report commit, PR, checks, and remaining blockers.

Do not bypass failed or pending checks, branch protections, security review, or acceptance gates. Never force-push, commit secrets or private test data, or merge BLOCKED/FAILED work as complete. If a required gate cannot run or the repository policy prevents merge, push only the reviewable branch when safe, record the blocker, and report it without claiming task completion. Release tags and downloads require a separate verified release decision; a source archive must not be described as an installer or protected product.
