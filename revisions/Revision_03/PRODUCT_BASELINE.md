# Product baseline

## Vision and objectives

ShieldPlus aims to give Windows 11 users a transparent, local-first security companion that complements Microsoft Defender. Sprint 0 establishes the evidence and engineering base; the application currently provides no protection.

Business objectives are: free/open-source distribution subject to license review; no mandatory account or cloud upload; preserve existing Windows protections; give users inspectable, reversible actions; and make unsupported coverage visible.

## Stakeholders and personas

| Stakeholder/persona | Need | Sprint 0 consequence |
|---|---|---|
| Local Windows user | Understand what is and is not protected; avoid surprise changes | Unknown-first status, clear source and scope, no background action |
| Power user / small-office administrator | Review scans, rules, updates, and evidence before authorizing | Typed, auditable contracts; narrow previews; no arbitrary path or SQL command |
| Maintainer | Reproducible builds, dependency visibility, safe rollback | Locked manifests, CI gates, license and vulnerability review |
| Security reviewer | Verify privilege and failure boundaries | Separate UI/service/worker/data trust zones and explicit unsupported states |
| Microsoft Windows platform | Preserve Defender, firewall, Secure Boot, HVCI, and UAC | No disabling or competing kernel driver in this sprint |

## Scope boundary

**Sprint 0:** governance, product/UX baseline, design system, editable wireframes/prototype, documented architecture and threat boundaries, feasibility review, buildable desktop shell, local theme setting, test/CI foundation.

**Sprint 1 MVP candidate:** onboarding/readiness, scan jobs with verified engines, quarantine, definitions/update status, activity/settings, and truthful dashboard. Exact release gate remains governed by the PRD and Windows VM evidence.

**Later or gated:** user-mode monitoring, USB automation, WFP firewall, web integration, behavioral analysis, vulnerability inventory, maintenance tools, Windows Update/driver functions. Native on-access protection requires a separate signed-driver and HVCI gate.

**Excluded:** replacing Defender, mandatory cloud reputation, telemetry, VPN, advertising, subscription, remote sample upload, registry cleaning, unsigned/test-signed drivers, and unverified success indicators.

## Backlog and rules

Canonical epics are E00–E09 in `docs/PRD.md`; FND-01–FND-07 cover this foundation batch. Feature-level dependencies and planned test IDs are in `docs/REQUIREMENTS_TRACEABILITY.md`. P0 means mandatory within that feature's target release slice, not that every P0 epic belongs in the S1 MVP.

Business rules retain the PRD: required engines must complete before a Clean verdict; unknown coverage remains Unknown; user-mode event monitoring is not pre-access enforcement; destructive actions need preview, authorization and recovery limits; Defender and native Windows protections remain enabled.

## Prioritization

| Priority | Meaning |
|---|---|
| P0 | Required for its target release slice |
| P1 | Valuable after the slice's safety and reliability gates |
| P2 | Advanced capability gated on platform and independent review |
| P3 | Optional research or future proposal |

## Governance

Use PRD for requirements, Spec Kit for baseline artifacts, and OpenSpec for proposed changes. Do not archive the Sprint 0 change until owner review and OpenSpec validation are complete. See [roadmap](../../docs/ROADMAP.md), [acceptance](ACCEPTANCE.md), and [handoff](HANDOFF.md).

