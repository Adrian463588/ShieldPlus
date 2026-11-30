# Revision and evidence governance
Use one canonical root repository; do not clone entire source per revision. Revision numbers are documentation/evidence batches, sprint numbers are delivery stages; they need not match. Git commit identifies source snapshot. Allocate next unused number; never rewrite accepted history. Work in isolated worktrees and integrate through review.
```text
revisions/
  Revision_01/  # historical snapshots
  Revision_02/
    OVERVIEW.md
    CHANGELOG.md
    PLAN.md
    TOOLCHAIN.md
    ACCEPTANCE.md
    HANDOFF.md
    snapshots/       # changed canonical docs only
    evidence/        # raw logs, screenshots, benchmark and actual test records when produced
  Revision_03/       # create only on next authorized change
```
Mandatory fields: revision ID/date, baseline commit or unknown, owner, goal, in/out scope, feature IDs, affected files, dependencies, planned acceptance, tool versions and permissions, evidence index, risk/blockers, actual status, approval and handoff. Evidence filename: `<feature-id>_<test-id>_<UTC timestamp>.<ext>`; no secrets or raw user paths. Missing evidence remains NOT RUN; never create fake log. Document test environment, command, exit code, expected/actual output, commit and fixture. Snapshot approved docs after review; root stays canonical. No duplicate source code or binaries in history; use Git tags/commit hashes and checksums where available. Store large evidence in approved local storage, not public Git by default.
