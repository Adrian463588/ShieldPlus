# Design

The assistant discovers available models in the desktop process. Rust sends requests to 127.0.0.1:11434 using bounded time, request size, response size and a single active stream. Cloud aliases require per-message consent and an Ollama-owned account session. ShieldPlus forwards only the current user-entered message in cloud mode. Cloud requests receive no tools, history, security reports or attachments.

An Ollama tool call can produce one typed suggestion with zero action-specific parameters. Confirmation happens in the trusted desktop. Quick, Full and Smart call the established scan flow. Custom paths, active job controls, cleanup, updates and reports use the existing screens and application permissions. Model output never becomes a path, file verdict or service credential.

Device inspection uses the current user context. File observations cover bounded regular files on fixed local drives and derive header metadata and SHA-256 from a read-only handle. Windows trust uses the offline cache and reports embedded signature coverage. Explicit approval saves one baseline and a bounded approval history using current-user DPAPI. A comparison reports observed change without remediation. Resource sampling uses Windows counters and existing local volume APIs. The installed app view uses uninstall metadata and never invokes uninstall strings.

Temporary cleanup stays in the matching user's local session. The service owns a single expiring preview and reopens each reviewed file through an exclusive handle. A changed or locked file is skipped. Existing UI and assistant navigation share the same preview and apply operation.
