# Background Scheduler

Requirement ID: E04-F03 (canonical acceptance in docs/PRD.md).

The service owns one persisted schedule and job coordinator. It supports configured daily/weekly Quick, Full, and Custom scans only after those scan modes are accepted. It records next execution, prevents duplicate equivalent jobs, supports cancellation, recovers a missed run once after restart, and recalculates after clock/time-zone changes. Sleep/resume and battery/resource decisions are explicit. Closing the desktop UI does not terminate the service-owned job.

Acceptance requires native Windows tests across restart, sleep/resume, clock/DST changes, duplicate prevention, cancellation, and UI reconnection.
