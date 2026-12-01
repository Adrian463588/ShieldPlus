## ADDED Requirements

### Requirement: Model selection and consent
The desktop SHALL display actual eligible models reported by Ollama. A cloud request SHALL require explicit user consent and contain only the current message.

#### Scenario: Local model selection
- **WHEN** a local model is selected and a user submits a message
- **THEN** the desktop streams its Ollama response through the loopback adapter and makes Stop available

#### Scenario: Remote model metadata
- **WHEN** a model is remote or its locality cannot be established
- **THEN** the desktop SHALL refuse the local request and SHALL require explicit cloud consent for a recognized Ollama cloud model

### Requirement: Action review
Model output SHALL only propose an enumerated action. The desktop SHALL wait for a user action before invoking existing application operations.

#### Scenario: Unknown or parameterized tool call
- **WHEN** a model submits an unrecognized action or supplies extra parameters
- **THEN** the desktop SHALL neither dispatch nor display it as an accepted action

### Requirement: Read-only inspection
File inspection SHALL bound its read size, refuse remote and reparse paths, report an actual SHA-256, and describe PE and cached embedded signature metadata with their coverage limits.

#### Scenario: Benign file changes
- **WHEN** the user captures a baseline, changes the file and inspects it again
- **THEN** the desktop reports the changed observation without issuing a threat verdict
