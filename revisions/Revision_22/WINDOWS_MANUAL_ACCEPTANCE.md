# Windows Manual Acceptance Procedure (`S13R-F09`)

Status: **`NOT RUN — HUMAN VALIDATION REQUIRED`**

These interactive checks require a physical or VM Windows 10/11 desktop session with display settings access, Narrator/NVDA, and interactive NSIS windows.

## 1. Windows Display Scaling (`100%`, `125%`, `150%`, `200%`)
1. Open **Settings → System → Display → Scale** on Windows 10/11 and set scale to `100%`, `125%`, `150%`, and `200%` (signing out/in or relaunching `shieldplus-desktop.exe` after each change).
2. Navigate through all 8 primary views (**Dashboard**, **Protection**, **Scan**, **Firewall**, **Privacy**, **Utilities**, **Activity**, **Settings**) and open the **Assistant** dock.
3. Verify: no clipped button labels, overlapping panels, unreadable contrast, or horizontal scrollbars inside WebView2.

## 2. Screen Reader & Keyboard-Only Navigation (Narrator / NVDA)
1. Start Windows Narrator (`Win + Ctrl + Enter`) or NVDA without touching the mouse.
2. Press `Tab` / `Shift+Tab` and `Enter` / `Space` across sidebar links, scan mode selectors, confirmation dialogs, and Activity category dropdowns.
3. Verify: every interactive control announces a clear role and accessible name, live scan status changes do not steal focus, and dialogs return focus cleanly on `Escape`.

## 3. Interactive NSIS Guard With Active `alpha.7` Sidecar
1. Install `ShieldPlus_0.1.0-alpha.7_x64-setup.exe` and keep `shieldplus-service.exe --local-session` running in the background.
2. Double-click `ShieldPlus_0.1.0-alpha.8_x64-setup.exe` interactively.
3. Verify: the Restart Manager guard aborts before uninstalling/overwriting `alpha.7` files and clearly instructs stopping the active ShieldPlus service first; after stopping the service, retrying setup completes cleanly while preserving SQLite history and settings.
