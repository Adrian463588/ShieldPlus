# IPC and schema delta

No IPC or database schema changes were made. Existing desktop Tauri commands cover runtime status, latest in-memory report, Quick Scan start/progress, and cancellation. They do not provide authenticated service IPC, reconnect-and-resynchronize behavior, or durable service-owned scan state.

No SQLite migration, service named pipe, WFP/firewall command, DNS policy command, browser-extension contract, or event schema was added. Those changes remain blocked until their prerequisites and authorization decisions are reviewed.
