# Execution prompt — Sprint 11
Act as Senior Rust/Tauri Engineer, Windows Security Engineer, BSA and QA lead. Execute sibling PRD_SPRINT_11.md, not merely summarize. Goal: Memperluas maintenance ala CCleaner secara aman, transparan, dan reversible bila memungkinkan.

1. Read root AGENTS and canonical docs, prior sprint evidence, TOOLCHAIN_RESEARCH.md and REPOSITORY_GAP.md. Inspect actual source and git status; list working features, gaps, blockers and exact baseline. Preserve dirty changes; use isolated worktree if available.
2. Use existing Spec Kit constitution, OpenSpec delta and Superpowers plan/TDD/review. Apply Karpathy and Ponytail; no duplicate abstractions. Verify selected skills/MCP origin/version/license before use. Do not install unreviewed code.
3. Implement approved E13 requirements through existing contracts. Prioritize P0; test actual workflows, error/partial/offline states. Windows API/PDH/WUA/SetupAPI existing adapters, sysinfo only if compatible and justified, rusqlite, existing IPC; Ponytail, Karpathy, UI UX Pro Max; Procmon/ETW in lab.
4. Enforce security policy, least privilege, explicit consent for mutations, no generic shell or arbitrary action, no fake results, no weakening Defender. Cloud optional and never receives security data. Preserve prior working behavior and original compact Crayon UI.
5. Execute native Windows tests specified in PRD, plus relevant regression. If environment unavailable, record BLOCKED/NOT RUN, do not fabricate. Fix regressions before advancing dependent work.
6. Update canonical docs through approved delta, RTM, acceptance, revision and evidence. Commit local after review, no publish/push without approval. Return matrix ID | implementation path | expected/actual | evidence | status, blockers, rollback and next sprint readiness.

Use the PRD as binding contract. Do not stop at a plan if actual environment allows implementation. Do not claim completed without evidence.
