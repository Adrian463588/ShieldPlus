# Performance report

No process-tree or workload benchmark was run. Idle CPU/RAM, history query latency under a production-sized database, peak memory, disk I/O, and UI responsiveness measurements are **NOT RUN**.

The implementation bounds one listing response to 25 metadata rows and avoids loading up to 8 MiB of JSON per row. The selected report is loaded separately. These are design bounds, not benchmark results.
