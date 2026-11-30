# Clickable prototype source

The clickable prototype is the local React/Tauri shell in [`apps/desktop`](../../../apps/desktop/). Start it with `npm ci` then `npm run dev` from that folder, or `npm run tauri:dev` for the native host. The browser version reports “Browser preview”; it does not query or change Windows security state.

Use the 29 screen routes and the Welcome → Overview → Quick Scan → Progress preview → Results preview → Quarantine empty-state journey. Theme selection is a real local UI preference. No scan, service, file, network policy, update, or cleanup operation is simulated as successful.

