# Performance report

No process-tree benchmark was run. Idle CPU/RAM, desktop and service memory, disk I/O, scan throughput, IPC latency, and UI responsiveness remain **NOT RUN**. There is no Windows Security Service in this slice to include in process-tree measurements.

Implementation controls currently present: SQLite calls are dispatched through Tauri's blocking worker pool, SQLite waits at most five seconds for a busy database, and report input is bounded to 8 MiB. These are design constraints, not measured performance results.
