# Local assistant

Reuse the Clean Crayon v2 palette, typography, buttons and focus treatment. Keep the current navigation, screens and status indicators intact. Add one dismissible assistant panel with a labelled model selector, conversation, composer and inline action review. Keep the existing protection UI visible. At narrow widths the panel fits within the viewport.

- Opening the panel starts discovery. Show loading until Ollama responds. Distinguish a reachable runtime, an empty model inventory and an unavailable runtime. Offer retry and the official setup page.
- Use the full model tag, distinguish cloud from local and never pick a cloud model automatically. Show streaming text as it arrives. Stop cancels the current request. Preserve conversation in memory until cleared or the desktop exits.
- A suggested scan shows its scope before confirmation. Show results and progress from the existing scan screen. Cleanup, update installation and other sensitive actions stay within their existing review flows.
- Tab order follows reading order. Escape dismisses the panel and focus returns to the launcher. Use text for state, 44 px targets, reduced motion and existing theme tokens.
