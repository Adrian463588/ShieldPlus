# Native Activity History smoke

- **Date:** 2026-12-01 (Asia/Jakarta)
- **Platform:** Windows native Tauri desktop; exact OS build not captured.
- **Build:** `npm run tauri:build` (`--no-bundle`), exit 0.
- **Launch:** Release `shieldplus-desktop.exe` from the feature worktree; process exited 0 after closing the window.
- **Observed route:** `http://tauri.localhost/#/activity`.
- **Observed backend state:** Native backend connected.
- **Expected:** Empty local database displays a truthful empty history, no fabricated scan rows, and a Quick Scan next action.
- **Actual:** Accessibility tree showed “No saved Quick Scan reports”, the local-storage explanation, and “Open Quick Scan”.
- **Result:** VERIFIED for native command registration and the empty-state path only.

The CUA screenshot was visible during the session but the tool did not expose a file export API. No runtime PNG is claimed or stored. See `../screenshots/activity-history-wireframe.png` for the design-only render.
