# Proposal: Sprint 0 project foundation

Status: proposed; owner and product approval pending.

## Why

The root contains Revision 02 planning documents but no Git repository, source manifests, Spec Kit project structure, OpenSpec structure, design prototype, or evidence folder. Sprint 0 needs a controlled foundation before production antivirus work.

## What changes

- Add a project constitution and a Spec Kit planning baseline that references the existing PRD.
- Add feature-level Sprint 0 acceptance and cross-links to test/evidence IDs.
- Add competitor/UX research, information architecture, screen inventory, tokens, FigCraft source, and a labelled clickable prototype.
- Add a minimal non-privileged Tauri shell and typed read-only runtime-phase contract.
- Add CI and local quality configuration for the actual workspace.

## Scope limits

No scanner, signature updater, Windows service, SQLite database, quarantine operation, firewall integration, WFP callout, Windows Update installation, driver, or real-time/on-access protection is included.

## Requirement IDs

`FND-01` through `FND-07` in `docs/PRD.md`.

## Risks

FigCraft MCP and OpenSpec CLI are unavailable in this session; FigCraft CLI is verified and OpenSpec artifacts are authored manually. A native antivirus claim would be unsafe because the service and engines are absent. Git history is initially absent, so the original baseline must be preserved before the first commit.
