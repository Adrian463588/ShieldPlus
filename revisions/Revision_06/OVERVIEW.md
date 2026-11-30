# ShieldPlus Revision 06 — GitHub source release

Date: 2026-12-01 (Asia/Jakarta)  
Owner: Adrian463588  
Baseline: GitHub bootstrap commit `8e2d1ba06c76423ff19088aa5342a3b88d86fec6`; original workspace had no `.git` metadata.  
Goal: publish the existing source repository with accurate project status, repository metadata, contribution/security guidance, and a source-only alpha release.  
Status: IN PROGRESS until PR CI, merge, tag, and release are verified.

## Scope

- Public GitHub repository and repository description/topics.
- Root README with the source-download link at the top and explicit release limits.
- GPL-3.0-or-later license notice, contribution/security policy, and pull request template.
- Consistent `0.1.0-alpha.1` metadata and source-only GitHub pre-release.
- Repository workflow guidance in `AGENTS.md` for verified commit, push, PR, and merge delivery.

## Non-goals

No Sprint 1 or Sprint 2 antivirus, service, filesystem monitor, USB scan, scheduler, quarantine, installer, or runtime feature is implemented by this revision. Sprint 2 remains unaccepted per Revision_05.

## Acceptance

See `ACCEPTANCE.md`, `TEST_RESULTS.md`, `REPOSITORY_SETUP.md`, and `HANDOFF.md`. A release is not complete until CI passes on the PR, the PR is merged, and the tagged release is available from GitHub.
