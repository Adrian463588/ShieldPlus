# Frontend Integration Status

The existing React/TypeScript screens and design system remain intact. Current API calls cover runtime status, latest scan, Quick Scan, and cancel. Settings theme preference is local to the frontend. No service reconnection, device feed, scheduler, persisted notification history, monitoring policy, resource profile, or background job synchronization exists.

Source screens explicitly label future or unavailable capabilities. Source search found test-only Tauri invoke mocks, not production fabricated detections or scan counters. No frontend source was changed. Existing UI tests verify screen metadata and API command wiring with mocks; they do not prove native IPC or Windows behavior.

The next integration must use typed commands for actions, Tauri Channels for progress, actual service state as the source of truth, and re-query/resynchronization after reconnect. Toggles must display pending, applied, and failed states based on backend confirmation. Do not expose monitoring, USB, or schedules as working until the service reports them active.
