# IPC Contract Status

The only implemented IPC is local Tauri command registration in apps/desktop/src-tauri. There is no desktop-to-service transport, authentication, authorization, reconnection, or service event stream.

Canonical contracts remain docs/IPC_CONTRACT.md and Rust DTOs in shieldplus-contracts. The OpenSpec change proposes service health, monitoring status, removable-device events and status, scheduled jobs, background scan state, resource profile state, and protection notifications as a delta. Requests must not trust frontend paths, file identity, caller permissions, or verdicts. Progress and event buffering must be bounded; reconnect returns a fresh authoritative snapshot.

This revision adds no implementation contract to the canonical document because no interface has been tested or accepted.
