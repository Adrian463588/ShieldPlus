# Background Scheduler Status

Status: NOT IMPLEMENTED. E04-F03 is BLOCKED by absent service lifecycle, durable schedule storage, and scan orchestration.

There are no persistent scan schedules, next-run calculations, job cancellation, duplicate prevention, missed-run recovery, time-change handling, or battery/resource policy. The desktop shell cannot execute background work after it closes.

The proposed owner is the Windows Security Service with persisted schedule records, UTC instants, explicit local recurrence/time-zone rules, a single active equivalent scan, and one-time missed-run reconciliation after restart. Do not add Windows Task Scheduler as a second overlapping scheduler unless a tested service-start requirement justifies it. Suspend/resume and DST behavior require native Windows tests before acceptance.
