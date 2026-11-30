# Contributing to ShieldPlus

ShieldPlus is an experimental Windows security project. Keep changes small, reviewable, and tied to the canonical requirements in `docs/PRD.md` or an accepted OpenSpec change.

## Before changing code

1. Read the root `AGENTS.md` and the applicable architecture, security, data, IPC, and test documents.
2. Identify the requirement IDs, acceptance criteria, dependencies, and affected revision evidence.
3. Keep the UI unprivileged and the domain layer independent of Windows APIs, Tauri, and SQLite.
4. Do not introduce mock results, optimistic protection indicators, cloud dependencies, or unreviewed runtime dependencies.

## Validate changes

Run the checks relevant to your change. For a broad Rust and desktop change, use the commands in the README and `.github/workflows/ci.yml`. Preserve raw command results and exit codes for claims about Windows-only behavior. Builds and browser tests do not prove service, USB, filesystem-monitoring, installer, or antivirus acceptance.

Use benign fixtures. Run EICAR only in an isolated, authorized environment. Never weaken Microsoft Defender or other Windows controls, and do not upload test files, logs containing user paths, credentials, or security data to public services.

## Pull requests

Use a focused branch and pull request. Include:

- Requirement IDs and user-visible or architectural behavior changed
- Acceptance criteria and tests actually run, including OS and fixture where relevant
- Security impact, limitations, and remaining risks
- Screenshots or logs only when useful and scrubbed of secrets and personal paths

Do not mark a requirement complete because a screen exists or compilation passed. Do not commit generated build output, local browser profiles, private test data, or credentials. See the Git workflow in `AGENTS.md` for the repository's required commit, push, and merge process.
