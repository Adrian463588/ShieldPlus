# Implementation plan

1. Confirm the merged Sprint 7 baseline and run its Rust workspace on Windows.
2. Implement the loopback Ollama client with encoded model selection, local/cloud policy, bounded streaming and cancellation.
3. Add a bilingual assistant panel with user-reviewed actions using existing scan and utility operations.
4. Audit upstream repository metadata and add independent read-only inspection features for PE headers, hashes and system resources.
5. Run native Windows smoke and regression tests, record residual security and packaging gates, and prepare a review branch.

Dependencies include an installed Windows WebView2, MSVC and Rust 1.100.0, Node 24.11.0 and a supported Ollama model for actual inference. Packaging, driver enforcement and production claims require their separate acceptance gates.
