# Persisted Quick Scan result

Status: implementation slice | source: [approved Scan Results frame](../../../../revisions/Revision_03/wireframes/ShieldPlus_Sprint_0.figcraft), frame `09 · Scan results`

## Goal

Replace the session-only result promise with the actual last report returned from the local Rust backend. Keep the approved compact result layout and existing tokens in `../tokens.json`; this change adds truthful storage copy and the engine label to each finding, without redesigning the screen.

## States

| State | UI behavior | Source |
|---|---|---|
| Loading | Existing app startup waits for `get_last_scan`; no result is shown before the backend reply. | Tauri command |
| Empty | “No saved scan result yet” with Quick Scan next action. | SQLite query returns no report |
| Content | Show the current scan or latest saved report, including the actual engine, signature and path for findings. | Persisted `ScanReport` |
| Error | Existing backend-disconnected message remains; never substitute a sample result. | Tauri command error |

## Acceptance

- A terminal scan is persisted before the frontend receives a successful report response.
- Reopening the desktop app loads the latest report through `get_last_scan`.
- A failed database write is reported as an error; the UI must not show an unsaved scan as a completed result.
- The screen does not claim full history UI, service-owned persistence, YARA-X runtime detection, or complete antivirus protection.

## Visual and accessibility notes

- Reuse the current Professional Crayon / restrained Soft Clay styles and existing semantic status labels.
- Keep the frame hierarchy, spacing, controls, keyboard order and focus states unchanged.
- Findings retain their signature and path; the engine label is plain text so attribution does not rely on color.
- No demonstration metrics or sample scan result are introduced.
