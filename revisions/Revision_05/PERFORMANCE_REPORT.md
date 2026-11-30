# Performance Report

Status: Sprint 2 performance NOT RUN.

No service, file watcher, USB scan, scheduler, active scan worker, or background process tree exists to benchmark. No current measurements were collected for idle CPU/RAM, event latency, USB detection, scan throughput, disk I/O, queue backpressure, or frontend responsiveness under background load.

Revision_04 contains a historical five-second idle process-tree sample: 375.41 MiB aggregate working set and 1.88% CPU, plus a 19,884,032-byte desktop executable. It is not a Sprint 2 result, did not cover a service or active scanning, and does not establish the PRD’s 10-minute resource target.

A fresh process-tree benchmark is required after service and workers exist, using a documented Windows host and workload. No performance target is marked met.
