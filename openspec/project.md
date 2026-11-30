# OpenSpec project context

ShieldPlus is a local-first Windows 11 x64 endpoint security suite. The product baseline is `docs/PRD.md`; architecture, data, IPC, and trust boundaries are in the linked root documents. Proposed changes are deltas and are not accepted requirements until reviewed. No deployed security capability exists in the initial baseline.

Keep Tauri unprivileged. Do not disable Windows security features. Never claim user-mode monitoring is on-access enforcement. Do not store samples, secrets, or raw user paths in OpenSpec artifacts.
