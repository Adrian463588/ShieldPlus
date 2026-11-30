# Design — Service-Owned Background Processing

## Ownership

Keep the React/Tauri process unprivileged. The Rust Windows Security Service owns event subscriptions, schedule evaluation, scan-job coordination, durable state, and notification source data. The existing scanner remains the engine adapter only after its production ClamAV/YARA-X and update gates are complete. The service is the single SQLite writer.

## Event processing

Normalize events to a volume/file identity and operation, deduplicate/debounce in a bounded queue, validate policy and caller-independent paths, wait for stable file contents, then scan and record the actual result. Queue overflow, watcher restart, volume removal, or service restart creates a monitoring gap. Reconcile the watched scope and report degraded coverage until reconciliation completes. Internal vault/update/cache paths must be excluded by service-owned policy without skipping user content silently.

The exact Windows watcher adapter remains an isolated POC decision. ReadDirectoryChangesW requires rescan after buffer overflow; a higher-level notify adapter is acceptable only if its rescan signal and restart behavior are verified.

## Device lifecycle

Register for device-interface change notifications and enumerate already-present interfaces on service startup. Deduplicate the registration/enumeration race. Resolve storage volumes and stable identifiers; drive letters are display details only. Wait for mount readiness and apply policy. Removal cancels or marks the scan Partial/Cancelled, and reconnect creates or resumes only after identity checks. Never execute removable content.

## Schedule lifecycle

Persist one authoritative schedule. Store execution instants in UTC and recurrence intent with explicit time-zone rules. Prevent equivalent concurrent scans; reconcile missed schedules once after restart. On clock/time-zone changes, recalculate next execution without duplicating a job. Resource profiles may reduce throughput or defer noncritical work, never silently switch off required protection.

## IPC and recovery

Expose typed service health, protection coverage, scan jobs, removable devices, schedules, resource state, and events through authenticated bounded local IPC. Tauri actions request operations; Tauri Channels carry progress; reconnect obtains a fresh state snapshot and then subscribes to events. If identity validation or impersonation fails, reject the operation.

No implementation decision is accepted until native Windows POC and integration tests pass.
