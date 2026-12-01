# ShieldPlus — Software Architecture & System Design
Revision 02 | Proposed | Architecture owner: TBD | Target Windows 11 x64

## 1. Overview and architectural drivers
Local-first endpoint suite. Protect availability, integrity and confidentiality while preserving Windows security controls. Prioritize least privilege, real evidence, bounded resource use, simple deployment and replaceable engines. No backend server, VPN, mandatory telemetry or mandatory account. See PRD for product requirements and SECURITY/THREAT_MODEL for controls.

## 2. C4 context
```mermaid
flowchart LR
 U[Local user] --> SP[ShieldPlus]
 A[Administrator] --> SP
 SP --> OS[Windows SCM / Defender / WFP / WUA]
 SP --> FEED[Official signature and signed update sources]
 SP --> DISK[Local filesystem and USB]
 SP --> DB[Local data vault]
```
External update sources are untrusted until verified; do not transmit local file data. No remote control plane.

## 3. C4 containers and trust boundaries
```mermaid
flowchart TD
 subgraph USER[Unprivileged user session]
 UI[React / TypeScript WebView] --> TA[Tauri Rust adapter]
 end
 subgraph SVC[Restricted service identity]
 PIPE[Named pipe ACL + caller authorization] --> APP[Application orchestration]
 APP --> DB[(SQLite)]
 APP --> V[Quarantine vault]
 APP --> UP[Update manager]
 APP --> WIN[Windows adapters]
 end
 subgraph WORK[Restricted worker / Job Object]
 SW[Scan worker] --> CL[ClamAV]
 SW --> YA[YARA-X]
 end
 TA --> PIPE
 APP --> SW
 WIN --> OS[Windows APIs]
 WIN -. separate signed driver gate .-> KM[Minifilter]
 UP --> SRC[Approved upstream sources]
```
UI never writes DB or performs privileged operations directly. Worker has bounded resources and no outbound network. Windows platform adapters are the only FFI boundary. Elevated operations use narrow typed interfaces, never general shell execution. Named pipe rejects remote clients; ACL plus per-request token-derived caller identity and authorization, not identity supplied in payload. Service-to-worker transport validated in S0/S1; no exposed unauthenticated clamd port.

## 4. Component responsibilities and ownership
| Component | Responsibility | Owner role | Dependencies |
|---|---|---|---|
| Desktop UI | Feature screens, accessibility, actual service state | UI | Tauri adapter, contracts |
| Domain/contracts | Verdicts, IDs, policy types, DTO and errors | Integrator | Rust std / serde as justified |
| Service/application | Jobs, authorization, orchestration, health | Service | Domain, ports, platform adapters |
| Scanner/worker | File inspection, resource limits, engine outcomes | Detection | ClamAV, YARA-X |
| Storage/quarantine | Transactions, audit, recovery journal | Storage | SQLite, Windows file APIs |
| Realtime/USB | Events, coalescing, reconciliation | Windows | SCM, filesystem and device API |
| Network | Owned firewall rules and DNS policy | Network | WFP / supported firewall API |
| Updates | Manifest validation, staging, rollback | Release | FreshClam, signed bundles |
| Utilities | Cleanup, startup, WUA and driver inventory | Windows | SetupAPI, WUA COM |
Dependency rule: UI → contracts; orchestration → domain/ports; concrete adapters implement ports. Avoid domain depending on Tauri, Win32 or SQLite. Split crates only when independently testable boundaries justify it.

## 5. Deployment and repository layout
```text
apps/desktop/src/features/<feature>/
apps/desktop/src-tauri/
crates/domain/ contracts/ service/ scanner/ storage/ windows-platform/
crates/realtime/ network/ updates/ utilities/  # only as needed
workers/scan-worker/
resources/rules/ licenses/
tests/fixtures/ integration/ security/ performance/
docs/  specs/  openspec/changes/  revisions/  .github/workflows/
```
Installer registers visible SCM service with least privileges, puts executables in protected Program Files and mutable service data in ACL-protected ProgramData. User UI preferences may reside in LocalAppData. No secrets in command arguments. Uninstall removes owned services and rules; explicit decision for quarantined files and user data. Actual paths and identities confirmed in ADR before implementation.

## 6. User flow and use cases
```mermaid
flowchart TD
 A[Launch or tray] --> H{Service healthy?}
 H -->|No| D[Degraded / disconnected with recovery guidance]
 H -->|Yes| O[Overview]
 O --> S[Select scan mode]
 S --> C[Confirm scope]
 C --> R[Run / pause / cancel]
 R --> V{Verdict}
 V -->|Detected| Q[Review / quarantine]
 V -->|Unknown or error| E[Partial report and retry]
 V -->|Clean| F[Actual scan report]
 Q --> X[Authorized restore or delete]
 O --> N[Network policy preview]
 N --> P[Authorize and apply / rollback]
 O --> M[Maintenance preview]
 M --> Z[Consent / execute / report]
```
| Use case | Preconditions | Main flow | Alternate / postcondition |
|---|---|---|---|
| UC01 scan | Service connected, caller authorized scope | Select mode → enqueue → real results | Denied file/engine failure → partial; cancellation reported |
| UC02 USB | Monitoring enabled, mount ready | Detect volume → bounded scan → event | Removed drive → cancel/partial; never auto execute |
| UC03 quarantine restore | Valid vault item, authorized caller | Preview collision → verify hash → restore | Conflict or corruption → refuse, keep vault and log |
| UC04 firewall | Admin authorization | Preview owned rule → apply transaction → verify | Failure rolls back own rules only |
| UC05 updates | Verified source or offline import | Download → verify → stage → activate → health | Failure retains last known good |
| UC06 cleanup / driver | Current preview or applicable signed package | Consent → validate → execute → report | Changed target/policy denial stops; reboot requires consent |

## 7. Sequence diagrams
```mermaid
sequenceDiagram
 actor U as User
 participant UI as Tauri
 participant S as Service
 participant W as Worker
 participant D as SQLite
 U->>UI: Start scan
 UI->>S: StartScan(mode, scope)
 S->>S: Authorize and validate
 S->>D: Persist queued job
 S-->>UI: Job ID
 S->>W: Bounded job with engine generation
 W-->>S: Outcomes and coverage
 S->>D: Commit results and state
 S-->>UI: Sequenced progress and terminal state
```
```mermaid
sequenceDiagram
 participant U as Updater
 participant F as Upstream
 participant S as Service
 U->>F: Fetch approved manifest/bundle
 U->>U: Verify signature, version and compatibility
 U->>S: Stage new generation
 S->>S: Health test and atomic activation
 alt validation fails
 S->>S: Keep or restore known-good generation
 end
```

## 8. Data architecture and ERD
SQLite, service sole writer; migrations numbered, transactional and tested; UTC timestamps, UUID text IDs, foreign keys enabled, indexes for bounded pagination. Logical schema below; exact DDL belongs to approved migration. ACL protection; OS-backed protection for secrets; no raw file bytes in DB. Full paths are sensitive, exports redacted by default. 
```mermaid
erDiagram
 SCAN_JOB ||--o{ SCAN_RESULT : contains
 SCAN_RESULT ||--o{ DETECTION : reports
 DETECTION ||--o{ QUARANTINE : may_isolate
 ENGINE_GENERATION ||--o{ SCAN_JOB : pins
 SCHEDULE ||--o{ SCAN_JOB : triggers
 SCAN_JOB ||--o{ EVENT : correlates
 UPDATE_JOB ||--o{ EVENT : correlates
 FIREWALL_RULE ||--o{ EVENT : correlates
```
| Entity | Key fields / types | Relationships / constraints |
|---|---|---|
| scan_job | id TEXT PK, mode TEXT, scope_json TEXT, status TEXT, generation TEXT, schedule_id TEXT nullable, counters INTEGER, timestamps TEXT | generation FK to immutable generation snapshot; schedule FK nullable; counters nonnegative |
| scan_result | id TEXT PK, job_id TEXT, file_identity TEXT, path TEXT, sha256 TEXT nullable, verdict TEXT, reason TEXT, coverage_json TEXT | job FK; index job_id; nullable hash for unreadable file |
| detection | id TEXT PK, result_id TEXT, engine TEXT, rule_id TEXT, severity TEXT, confidence REAL, action_state TEXT | result FK; confidence 0–1 when calibrated, otherwise nullable |
| quarantine | id TEXT PK, detection_id TEXT, vault_id TEXT UNIQUE, original_path TEXT, sha256 TEXT, size INTEGER, state TEXT | detection FK; journaled transitions; no silent overwrite |
| engine_generation | id TEXT PK, engine TEXT, version TEXT, signature_version TEXT, source TEXT, manifest_hash TEXT, verified_at TEXT, active INTEGER | immutable generation; one active per engine; aggregate snapshot references versions |
| schedule | id TEXT PK, kind TEXT, scope_json TEXT, timezone TEXT, next_run TEXT, enabled INTEGER | unique execution key in implementation prevents duplicate job |
| event | id TEXT PK, timestamp TEXT, category TEXT, severity TEXT, correlation_id TEXT, redacted_details_json TEXT | polymorphic correlation, not FK to multiple tables; index timestamp/severity |
| firewall_rule | id TEXT PK, owner_id TEXT, application_identity TEXT, direction TEXT, action TEXT, profile TEXT, state TEXT, platform_rule_id TEXT, revision INTEGER | unique owned platform ID; optimistic revision |
| settings | key TEXT PK, value_json TEXT, revision INTEGER, updated_at TEXT | allowlisted typed values; optimistic revision |
| update_job | id TEXT PK, provider TEXT, version TEXT, state TEXT, error_code TEXT nullable, reboot_required INTEGER | index state/date where timestamp added |
| exclusion (proposed) | id TEXT PK, scope TEXT, reason TEXT, actor TEXT, revision INTEGER, created_at TEXT | authorized scope; audit on change |
| action_journal (proposed) | id TEXT PK, kind TEXT, target_id TEXT, state TEXT, correlation_id TEXT, updated_at TEXT | recoverable multi-step operations; no arbitrary executable payload |
ERD correlation links are logical rather than enforced FKs. A multi-engine snapshot may use a separate join table after contract approval; do not overload a single engine generation as the whole set. Retention proposed 30 days detailed events/results; keep records required by quarantine and audit. Purge in dependency order. Reconcile vault and journal after crash. See DATA_SCHEMA.md for baseline; this revision adds nullable schedule linkage, exclusion and action journal proposals, subject to migration review.

## 9. State machines and IPC
```mermaid
stateDiagram-v2
 [*] --> Queued
 Queued --> Running
 Queued --> Cancelled
 Running --> Paused
 Paused --> Running
 Paused --> Cancelling
 Running --> Cancelling
 Cancelling --> Cancelled
 Running --> Completed
 Running --> Partial
 Running --> Failed
```
Protocol: bounded versioned length-prefixed typed requests, request ID and negotiated version. Validate caller and payload before action; admin policy for global settings, firewall and install. Events sequenced; reconnect snapshot and gap recovery. Error codes stable: Unauthorized, InvalidInput, Unsupported, Conflict, Busy, EngineUnavailable, PartialCoverage, Timeout, Internal. See IPC_CONTRACT.md. Add typed operations for exclusions, schedules, update status and device events when corresponding epic begins; no generic shell/SQL endpoint. Destructive preview binds actor, scope, identity, revision and expiry.

## 10. Quality, performance and security
Bound queues, workers, archive depth/size/time, cache validity and retries; measure p95 status IPC and idle/scan resource budgets per PRD. Correlation IDs, redacted structured logs, real engine health, stale definition state, partial scan counts. Test network isolation, authorization, reparse points, races, malformed messages, update rollback, service crash and actual Windows UI. Preserve Defender and Windows Firewall. Minifilter requires separate approved WDK/signing/HVCI/compatibility ADR. No test-signed production driver. Recovery must not claim clean after errors.

## 11. ADR register
| ADR | Decision | Status / alternatives |
|---|---|---|
| ADR-001 | Modular monolith + isolated workers | Proposed; reject microservices for local deployment |
| ADR-002 | Rust service + Tauri React UI | Proposed; Rust-only frontend not required |
| ADR-003 | ClamAV + YARA-X adapter | Proposed; reject rewrite; licensing and memory spike |
| ADR-004 | SQLite sole writer | Proposed; reject frontend direct DB |
| ADR-005 | User-mode first; minifilter separately gated | Proposed; reject unsafe signing bypass |
| ADR-006 | Supported firewall/WUA APIs | Proposed; reject driver scraping and TLS MITM |
| ADR-007 | Signed update generations and rollback | Proposed; reject unsigned download execution |

## 12. Preserved architecture baseline

Revision 03 authority note: `DATA_SCHEMA.md` is the canonical logical table/field dictionary. The ERD in this document is conceptual; proposed ERD extensions are not implemented migrations. Any field-level difference must be reconciled in `DATA_SCHEMA.md` before implementation.

# Architecture
## Decisions
Modular monolith with process isolation; Rust core, Tauri v2 + React/TS/Vite frontend (UI only), SQLite via rusqlite; Tokio bounded tasks, tracing, serde, windows-rs, reqwest/rustls, YARA-X. ClamAV and FreshClam are upstream native executables, not rewritten Rust. Use licensed redistributable artifacts after audit. No web server or Kubernetes.

```mermaid
flowchart TD
 UI[Tauri unprivileged UI] --> IPC[Authenticated local named pipe]
 IPC --> S[Rust Windows Service]
 S --> W[Restricted scan workers]
 W --> C[ClamAV adapter]
 W --> Y[YARA-X adapter]
 S --> P[Windows platform adapters]
 S --> Q[Quarantine and SQLite]
 S --> U[Verified update manager]
 P --> N[Firewall WFP / USB / ETW / WUA]
 P -. gated .-> K[Signed minifilter]
```
## Repository target (create only as needed)
```text
apps/desktop/{src,src-tauri}
crates/{domain,contracts,service,scanner,storage,windows-platform}
crates/{realtime,network,updates,utilities} # later when justified
workers/scan-worker
resources/{rules,licenses}
tests/{fixtures,integration,security,performance}
openspec/changes/
specs/
.github/workflows/
```
Domain no dependency on Tauri, Win32 or SQLite. Application orchestrates ports (Scanner, PolicyStore, EventSource, QuarantineStore, UpdateProvider); adapters implement them. Avoid trait per trivial function. Shared DTO version owned by contract agent. UI queries typed client; only service writes database. Service uses restricted service identity with specific privileges; dedicated elevated helper only for required operations, no generic executor. Worker low privilege, Job Object resource caps, no outbound network, bounded input and timeouts; launch using absolute verified executable path, no shell. Prefer streaming file content via private channel; do not expose unauthenticated clamd TCP port to network or local users. Validate protocol and actual Windows transport; fall back to restricted per-job scanner when needed.

## Scan flow
Discover scoped files -> open validated handles -> identity/hash/cache check -> bounded scan queue -> engine outcomes -> aggregate verdict -> policy -> quarantine or alert -> persist event -> UI. Detected wins; clean only if all required engines completed; encrypted archives, denied paths and limits count as partial/unknown. Cache keyed by identity, content metadata/hash and engine/rule generation; revalidate on use. Avoid reparse loops, TOCTOU and cross-volume unsafe moves. Snapshot engine generation per job. Pause at safe boundary, cancel workers cooperatively then terminate boundedly. Full scan cannot promise unreadable sectors or inaccessible files.

## Windows integration
S2 ReadDirectoryChangesW/notify and device notifications with reconciliation; not pre-access blocking. S3 start with supported firewall rules or WFP user-mode policy, one owned provider/sublayer, transactional changes; preserve Defender Firewall. DNS and extension separate. S4 evaluate signed minifilter with WDK and official samples; Rust driver tooling maturity must be assessed; small C/WDK shim acceptable only if documented and reviewed. Never ship test-signed driver to users. Service startup recovery and graceful shutdown via SCM; no hidden persistence. S6 WUA COM and SetupAPI inventory; respect Windows policy, no forced reboot.

## Failure model
Engine offline/stale -> degraded, worker crash -> partial job with bounded retry, event overflow -> rescan, IPC unavailable -> disconnected UI, update failure -> known-good generation, firewall failure -> rollback own transaction, DB corruption -> safe recovery/export; no green protection status on unknown. Minifilter fail-open/fail-closed choice requires explicit threat/availability review, bounded timeout and audit; default early release no kernel enforcement.

## Sprint 08–12 Local AI & Security Expansion (`Revision 14`)
- **Ollama Boundary (`E10`–`E11`)**: Unprivileged `shieldplus-desktop` calls loopback `http://127.0.0.1:11434` (`no_proxy`, `Policy::none()`, context clamped `2048..=4096`, max 1 stream). `shieldplus-service` remains offline from AI APIs and owns all OS/SQLite actions via validated `ServiceOperation` frames.
- **Security Intelligence (`E12`)**: Adds user-authorized Integrity Baselines, alert-only synthetic Canary decoys, bounded PE + WinTrust/Catalog inspection (`inspect.rs`), and deduplicated cross-engine threat correlation in SQLite v3. Sigma/Suricata/ML/minifilter remain explicitly deferred (`E12-F06`).
- **Windows Maintenance (`E13`)**: Adds opt-in Edge/Chrome `Cache_Data`-only & Recycle Bin previews (`SHEmptyRecycleBinW` gated by `confirmed: true`), Win32 + DXGI hardware metrics (reporting thermal sensors `Unknown` without unverified drivers), and publisher-enriched software inventory.
