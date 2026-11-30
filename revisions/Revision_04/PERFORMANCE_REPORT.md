# Performance report

Status: **BLOCKED / partial measurements only**.

Environment: Windows 11 Pro x64, build 26300. One release desktop-shell sample (5 seconds, idle, no ClamAV configuration and no service) observed 8 processes including WebView2, 375.41 MiB aggregate working set, and 1.88% aggregate CPU. The release desktop executable is 19,884,032 bytes (18.96 MiB). Raw sample: `evidence/benchmarks/idle-process-tree.log`.

This is one short idle observation, not a baseline or an acceptance benchmark. Startup timing, active ClamAV scan throughput, CPU/disk I/O under scan, peak memory, YARA rule compile cost, concurrent operation contention, and whole-system impact were not measured. The observed process tree did not include a service or scanner worker. No production performance claim is made.
