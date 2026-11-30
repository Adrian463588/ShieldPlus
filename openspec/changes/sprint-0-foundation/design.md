# Design: Sprint 0 project foundation

## Boundary

React/TypeScript/Vite renders the UI. Tauri exposes one read-only `get_foundation_status` command. A separate Windows service and authenticated named-pipe protocol remain future architecture; the shell does not impersonate them. The Rust contract reports only `Unknown` or `Unsupported` for security integrations.

## Data and IPC

No SQLite schema or filesystem mutation is introduced. The new command returns a serializable application phase and capability-status list. Sensitive operations stay out of the command registry until a service and authorization model exist.

## UX

The prototype uses local original ShieldPlus styling and contains explicit “Prototype only — no scan or protection is active” copy. Interactive links navigate between design frames and change only prototype view state. The app shell includes navigation and a local light/dark preference, not simulated scan jobs.

## Tooling

Use exact Tauri/React/Vite package versions and lockfiles, `cargo fmt`, Clippy, Cargo tests, frontend typecheck/test/build, and Windows Tauri build. OpenSpec CLI validation is unavailable and must stay blocked in the evidence record.

## Rollback

The app shell has no privileged operations and no persistent security state. Remove the new source/manifests to revert the scaffold; preserve documentation and prior revision artifacts.
