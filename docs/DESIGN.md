# Design system — Professional Crayon / Soft Clay
Bitdefender screenshots inform navigation and feature hierarchy only. Create original ShieldPlus visual identity: warm neutral canvas, ink outlines, restrained clay surfaces and hand-drawn shield illustrations for empty states; no copy of brand assets. Security state uses icon + text + color. No decorative charts, gratuitous gradients, huge cards, glass blur, emoji icons or marketing copy.

## Tokens (proposed)
Light bg #F7F5EF, surface #FFFFFF, ink #202B35, muted #52606C, accent #2359B0, border #D9DDE1, success #17663C, warning #87530C, danger #A62632. Dark bg #151B23, surface #202936, ink #F2F4F7, accent #8BB5FF. Validate WCAG 2.2 AA contrast across states. Segoe UI/system fallback; 14 body, 12 metadata, 20 section, 28 page title. 4/8 spacing scale, 10–14 radius, 1px border, subtle clay inset only on key controls. Sidebar 208–224px expanded / 64px collapsed; min interactive height 36–44px; visible focus ring; no custom window chrome unless needed.

Revision 03 machine-readable tokens live in `design/tokens.json`; a review snapshot is stored under `revisions/Revision_03/design-tokens/`. Prototype screens are labelled demonstration-only and are not evidence of backend capability.

## Screens
| Screen | Content / interactions |
|---|---|
| Overview | Health banner with engine coverage, signature age, Defender coexistence, quick/full/custom scan and recent actionable events |
| Protection | Antivirus, monitoring vs on-access enforcement, removable media, ransomware, cryptomining, exclusions, schedules |
| Scan | Scope picker, job status, actual enumerated/scanned/skipped counts, pause/cancel, indeterminate when total unknown, result details |
| Network | Application rules, active connections, inbound/outbound, network profile, DNS/blocklist health; apply and rollback |
| Privacy | Camera/mic OS activity, anti-tracker/domain controls, browser extension state, optional parental local controls |
| Quarantine | Search/filter, threat name, path, hash, time, engine, restore/delete with reason and confirmation |
| Utilities | Cleanup preview, startup management, shredder warning, OS updates, driver inventory and update review |
| Activity | Severity filters, timeline, event details, export with privacy redaction |
| Settings | General, protection, updates, exclusions, resources, accessibility, about/licenses; real toggles with pending/error state |

## Interaction rules
120–180 ms hover/focus, 180–240 ms page transition only when helpful; honor reduced motion and high contrast. Skeleton only during actual initial load, not artificial delay. Keep last-known status marked stale on refresh. Breadcrumb only for nested detail pages, e.g. Protection > Antivirus > Exclusions. Use tooltips for icon-only actions, keyboard Tab/Shift-Tab/Esc, clear focus restoration, accessible dialog names. Toasts for reversible minor actions, persistent alerts for protection failures. Toggle shows requested/pending/applied or failure; revert on backend rejection. Destructive action confirmation names exact scope. Responsive dense two-column desktop layout, single column at narrower width; avoid horizontal scroll except data tables. Real Windows tray status, close-to-tray preference and explicit Exit UI action without stopping service.

## Acceptance
Screenshot light/dark at 1024×640, 1366×768, 1920×1080 and 100/150/200% DPI; keyboard and screen-reader pass. Test loading/empty/error/stale/offline/permission denied/partial states for every feature. No lorem ipsum, fabricated counters or inactive buttons masquerading as working. Illustrations original SVG only; no 3D engine.


## Revision 02 alignment
Canonical product feature IDs and business rules: [PRD](PRD.md); architecture and proposed ERD extensions: [ARCHITECTURE](ARCHITECTURE.md); [traceability](REQUIREMENTS_TRACEABILITY.md). Use [agent tool registry](AGENT_TOOLCHAIN.md), [revision workflow](REVISION_WORKFLOW.md) and [wireframe workflow](WIREFRAME_WORKFLOW.md) for current governance. Historical baseline remains intact; proposed schema/IPC additions require approved migration/change delta before implementation.
