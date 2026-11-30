# Architecture review

## C4 context

```mermaid
flowchart LR
  User[Local Windows user] --> UI[ShieldPlus desktop UI]
  UI --> Windows[Windows Security / Defender]
  UI -. Sprint 0 typed read-only contract .-> Core[ShieldPlus Rust foundation contract]
  UI -. future, authorized IPC .-> Service[Restricted Windows service]
  Service -. future bounded request .-> Worker[Isolated scan worker]
  Worker -. future results .-> Store[(SQLite sole writer)]
  Worker -. future adapters .-> Engine[ClamAV / YARA-X]
  Update[Verified update source] -. future signed bundle .-> Service
```

Current code is only the UI and a read-only foundation status command. Windows APIs, service, worker, SQLite, engines and updater boxes are planned; dashed arrows are not implemented.

## Container and component boundaries

| Container/module | Trust/privilege | Sprint 0 status |
|---|---|---|
| React/TypeScript/Vite UI in Tauri WebView | Unprivileged; user-controlled input untrusted | Implemented shell/navigation/theme |
| Tauri Rust host | Unprivileged; narrow typed IPC | Read-only static foundation status command |
| `shieldplus-contracts` | Platform-independent domain contract | Implemented serialized status types |
| Windows service | Restricted service identity; authorizes every sensitive request | Not created |
| Scan worker | Isolated low-privilege process; bounded resources and paths | Not created |
| SQLite writer | Sole writer; schema/migrations and transaction ownership | Schema documented only |
| Engine adapters | Child-process/library isolation and health/deadline handling | Not created |
| WFP/driver adapter | Platform-specific, signed, policy-preserving | Not created |

```mermaid
flowchart TB
  subgraph UserSession[User session]
    WebView[React UI]
    TauriHost[Unprivileged Tauri host]
    WebView -->|typed commands, explicit origin| TauriHost
  end
  subgraph ServiceBoundary[Future restricted boundary]
    Service[Authenticated Windows service]
    Worker[Bounded scan worker]
    DB[(SQLite writer)]
    Service -->|validated job handle| Worker
    Worker -->|typed result| Service
    Service -->|single-writer transaction| DB
  end
  TauriHost -. future authenticated local IPC .-> Service
```

## Data model and schema authority

[`docs/DATA_SCHEMA.md`](../../docs/DATA_SCHEMA.md) is the canonical logical field dictionary. `docs/ARCHITECTURE.md` contains a proposed ERD extension; it is not a migration. Revision 03 introduces no database code. See [DATABASE_SCHEMA](DATABASE_SCHEMA.md) and `diagrams/erd.mmd`.

## Current IPC sequence

```mermaid
sequenceDiagram
  participant UI as React UI
  participant Host as Tauri command
  participant Contract as shieldplus-contracts
  UI->>Host: invoke get_foundation_status()
  Host->>Contract: FoundationStatus::sprint_zero()
  Contract-->>Host: Unknown / NotImplemented states
  Host-->>UI: typed read-only status
  Note over UI,Contract: No service query, file access, database, or protection action
```

## Future scan flow

```mermaid
sequenceDiagram
  participant UI
  participant Svc as Restricted service
  participant Job as Isolated worker
  participant Engine as Scan adapters
  participant DB as SQLite writer
  UI->>Svc: request scan(scope preview token)
  Svc->>Svc: authenticate caller; validate token, scope, policy
  Svc->>Job: bounded job handle
  Job->>Engine: scan authorized file handle
  Engine-->>Job: verdict, coverage, errors, deadline
  Job-->>Svc: immutable terminal job result
  Svc->>DB: persist transaction; emit correlated event
  Svc-->>UI: typed progress/result event
```

## Status state machine

```mermaid
stateDiagram-v2
  [*] --> Unknown
  Unknown --> Healthy: verified sources complete and fresh
  Unknown --> Degraded: partial coverage or dependency unavailable
  Healthy --> Degraded: source stale, error, or capability lost
  Healthy --> Unknown: source disconnected or identity unresolved
  Degraded --> Healthy: recovery verified
  Degraded --> Unknown: result no longer trustworthy
  note right of Unknown: Sprint 0 starts here; never infer Clean
```

## Architecture decisions (Sprint 0)

| ADR | Decision | Rationale / consequence |
|---|---|---|
| ADR-01 | PRD is the canonical product requirement source; OpenSpec is delta governance | Prevent duplicated requirements; new change waits for validation |
| ADR-02 | Domain contract remains independent of Tauri, SQLite and Win32 | Keeps testable boundary; adapters are not yet built |
| ADR-03 | UI stays unprivileged; sensitive operations belong to an authenticated service | Reduces WebView impact; service auth design still needs native review |
| ADR-04 | Sprint 0 status is Unknown/NotImplemented, never green | Prevents prototype from implying protection |
| ADR-05 | Worker isolation and SQLite sole writer are future constraints | Bounds blast radius and simplifies recovery; no runtime proof yet |
| ADR-06 | `DATA_SCHEMA.md` owns logical field definitions | Architecture ERD additions must be reconciled before migration |
| ADR-07 | No driver/minifilter in Sprint 0 | Production signing, HVCI and failure testing require dedicated Windows lab |

## Threat boundaries

The current shell exposes one read-only command and no filesystem, network, SQL, or privilege-changing APIs. Future IPC must authenticate caller identity at the service, validate stale scope previews and handles, use bounded messages/deadlines, and never trust paths/identity asserted by the WebView. See [SECURITY](../../docs/SECURITY.md) and [THREAT_MODEL](../../docs/THREAT_MODEL.md).

