# Quick Scan runtime states

Feature: E01-F01, E01-F05, E01-F06. This Sprint 1 wireframe supplements the Sprint 0 screen inventory and keeps its navigation, colors, typography, and compact desktop layout.

## States

- **Ready:** show the backend-reported ClamAV and definition state, documented scan locations, and Start Quick Scan. Disable start when the engine is unavailable or another job is active.
- **Running:** show only measured counts and current item; total duration/remaining percentage is unknown. Cancel is enabled while the job is active.
- **Partial / Unknown:** show the actual verdict, scanned/skipped/error counts, engine coverage, and the reason a Clean verdict was withheld.
- **Detected:** show the actual engine signature and file path; quarantine remains unavailable in this slice.
- **Error / disconnected:** explain engine, IPC, or browser-preview failure and give a safe retry/recovery action.
- **Cancelled:** preserve counts and label the result Cancelled; never convert it to Clean.

No example file path or count in the wireframe is presented as a scan result. Runtime values come from the Rust command and Tauri Channel.
