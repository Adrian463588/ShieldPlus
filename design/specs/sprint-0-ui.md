# Sprint 0 UI design brief

## Purpose

Show how a transparent, local-first endpoint security suite could organize its work. The frames and HTML prototype are design artifacts, not an operational security product.

## Art direction

Use warm paper canvas, ink-first typography, compact surfaces, restrained clay depth, and one original hand-drawn shield line as the signature. Let state labels and next actions carry the interface. Avoid copied vendor logos, green “safe” claims without source data, decorative charts, fake counters, and product add-ons outside ShieldPlus scope.

## Layout

- Left navigation grouped by user job: Overview; Scan and quarantine; Protection; Network; Privacy; Maintenance; Activity; Settings.
- Main pane uses one clear heading, a status explanation, then task actions or a short list.
- MVP desktop pages use a 208–224 px rail and one/two content columns; narrow widths collapse navigation and stack content.
- Nested details use breadcrumbs; top-level pages do not repeat an eyebrow label.

## State and copy rules

- Every protection card shows capability, source/freshness, and `Unknown`, `Unsupported`, or `Degraded` when unavailable.
- The prototype header says “Prototype only — no scan or protection is active.” Example result screens say “Illustrative scenario; no file was scanned.”
- Buttons in the prototype change views only. Destructive operations end with a “Not executed” preview state.
- Loading, empty, error, offline, permission, stale, pending, success, and degraded views appear in `revisions/Revision_03/SCREEN_INVENTORY.md`.

## MVP high-fidelity views

Welcome/readiness, Overview, Scan scope, Scan progress, Scan results, Quarantine review, and Settings. All other planned screens remain low-fidelity for Sprint 0.
