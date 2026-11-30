# Design system

## Identity and tokens

Professional Crayon with restrained Soft Clay: warm paper background, ink-first text, compact surfaces, subtle inset depth on one status/primary control, and one original double-line shield illustration. Reference screenshots informed navigation and task hierarchy only. No copied logo, stock mascot, decorative gradients, fake counts, or status color without text.

Canonical tokens: [`design/tokens.json`](../../design/tokens.json); implementation mirror: `apps/desktop/src/tokens.css`; native FigCraft file stores matching palette, grid and radii. Token values remain proposed until product/design review.

## Visual tokens

| Category | Values |
|---|---|
| Light/dark palette | Canvas, surface, raised surface, ink, muted, border, primary, success, warning, danger, unknown, focus |
| Spacing | 4, 8, 12, 16, 24, 32, 48 px |
| Corners | 8, 12, 16 px |
| Type | Segoe UI/system; title 28/36, section 20/28, body 14/20, metadata 12/16 px |
| Elevation | One low surface shadow; restrained inset clay on one primary/status surface |
| Motion | 140 ms control feedback, 200 ms page transition; disable non-essential motion under reduced-motion preference |

## Components and behavior

- App shell: grouped text navigation, breadcrumb, shell/preview connection label, page footer.
- State chip: text label plus mark; `Unknown`, `Unsupported`, `Not implemented`, `Empty`, and `Demonstration view` use semantic styles.
- Status panel: state, reason, data source/freshness, and next safe action.
- Action card: navigates to a review screen; no security action appears enabled.
- Empty/error/offline panels: recovery text first; error detail is not silently discarded.
- Inputs: visible labels, native select/checkbox behavior, persistent local theme setting with fallback when storage fails.
- Dialog/confirmation design pattern: exact target and effect summary, cancel as safe default, second confirmation for irreversible change; not wired to system operations in S0.
- Progress design pattern: determinate only from measured counters; indeterminate when total is unknown; pause/cancel only when actual worker supports it.
- Notifications: severity/source/time/action, text and icon; no promotion or unexplained count.

## Accessibility and responsive behavior

WCAG 2.2 AA targets: normal text contrast >=4.5:1; large text >=3:1; visible keyboard focus; semantic anchors/controls; labelled inputs; status conveyed by text and mark; 44 px web touch target; no focus trap; reduced motion. Desktop design targets 320, 375, 768, 1024, and 1440 px widths, 100–200% text scaling, and narrow-height scrolling. Actual browser checks are recorded in Acceptance, not assumed from tokens.

