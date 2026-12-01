# Execution prompt — Sprint 10
Act as Senior Rust/Tauri Engineer, Windows Security Engineer, BSA and QA lead. Execute sibling PRD_SPRINT_10.md, not merely summarize. Goal: Menambah kemampuan yang benar-benar belum ada berdasarkan audit sepuluh referensi.

1. Read root AGENTS and canonical docs, prior sprint evidence, TOOLCHAIN_RESEARCH.md and REPOSITORY_GAP.md. Inspect actual source and git status; list working features, gaps, blockers and exact baseline. Preserve dirty changes; use isolated worktree if available.
2. Use existing Spec Kit constitution, OpenSpec delta and Superpowers plan/TDD/review. Apply Karpathy and Ponytail; no duplicate abstractions. Verify selected skills/MCP origin/version/license before use. Do not install unreviewed code.
3. Implement approved E12 requirements through existing contracts. Prioritize P0; test actual workflows, error/partial/offline states. sha2, windows WinVerifyTrust supported API, existing ClamAV/YARA-X, reviewed bounded PE parser only if justified; cargo-fuzz on benign parser inputs, cargo-audit/deny, EICAR/AMTSO, Graphify optional, security audit skill supplemental.
4. Enforce security policy, least privilege, explicit consent for mutations, no generic shell or arbitrary action, no fake results, no weakening Defender. Cloud optional and never receives security data. Preserve prior working behavior and original compact Crayon UI.
5. Execute native Windows tests specified in PRD, plus relevant regression. If environment unavailable, record BLOCKED/NOT RUN, do not fabricate. Fix regressions before advancing dependent work.
6. Update canonical docs through approved delta, RTM, acceptance, revision and evidence. Commit local after review, no publish/push without approval. Return matrix ID | implementation path | expected/actual | evidence | status, blockers, rollback and next sprint readiness.

Use the PRD as binding contract. Do not stop at a plan if actual environment allows implementation. Do not claim completed without evidence.
