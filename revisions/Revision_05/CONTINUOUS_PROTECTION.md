# Continuous Protection Status

Status: NOT IMPLEMENTED. E04-F01 is BLOCKED by the missing production scan pipeline, service, and persistent event/job writer.

No filesystem watcher is registered by the application. No actual file creation, write, rename, or move event reaches a scanner. No monitored locations, watch coverage, event deduplication, stable-file readiness, scan cache, overflow reconciliation, restart reconciliation, or monitoring-gap status exists.

Proposed event sequence: Windows notification → normalized event → dedupe/debounce → policy and identity validation → bounded scan queue → stable-file validation → production ClamAV and YARA-X scan → response policy → service-owned SQLite transaction → frontend notification. Only the service should own background monitoring. User-mode scanning observes changes after notification and is not pre-access enforcement.

Microsoft documents that ReadDirectoryChangesW can discard all buffered notifications when overflow occurs and reports zero transferred bytes; the application must enumerate to determine changes. Any implementation must reconcile and show degraded coverage until reconciliation completes. Source: https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-readdirectorychangesw
