# Project foundation specification delta

## ADDED Requirements

### Requirement: Canonical baseline and traceability

The project SHALL keep one authoritative product baseline and map each planned feature to a unique ID, priority, target sprint, dependency, acceptance criterion, test ID, and evidence status.

#### Scenario: Sprint 0 foundation is reviewed

- **WHEN** a Sprint 0 requirement is reviewed
- **THEN** its acceptance, dependency, test ID, and status resolve through `docs/PRD.md`, `docs/REQUIREMENTS_TRACEABILITY.md`, and the Revision 03 acceptance report.
- **AND** later runtime acceptance remains assigned to its actual target sprint.

### Requirement: Prototype truthfulness

The design prototype SHALL identify itself as non-production and SHALL NOT imply that a scan, service, protection engine, signature database, or network policy is active.

#### Scenario: User opens a security screen in the prototype

- **WHEN** the user navigates to a planned capability
- **THEN** the screen identifies it as a design prototype and describes the expected interaction without claiming an actual security result.

### Requirement: Non-privileged application shell

The Sprint 0 Tauri shell SHALL expose only read-only foundation-phase state and SHALL not perform file scanning, privileged operations, or Windows security configuration changes.

#### Scenario: Shell requests runtime phase

- **WHEN** the frontend requests application phase
- **THEN** Rust returns typed `Unknown`/`Unsupported` capability states for unimplemented integrations.
- **AND** no capability is presented as protected or healthy.

### Requirement: Revision evidence

The revision SHALL report tool versions, actual command outcomes, unavailable integrations, and all unrun native security acceptance as `NOT RUN` or `BLOCKED`.

#### Scenario: Sprint 0 evidence is incomplete

- **WHEN** a requested gate requires an absent tool, service, engine, or isolated VM
- **THEN** the acceptance report names the missing prerequisite and records `BLOCKED` or `NOT RUN` without inventing evidence.
