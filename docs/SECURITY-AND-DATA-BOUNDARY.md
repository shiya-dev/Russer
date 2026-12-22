# Prototype security and data boundary

Phase 1 keeps browsing state in memory. It does not persist cookies, history, downloads, or session restoration. No account, telemetry, remote suggestions, extensions, autofill, or private-mode claims are included.

The browser-owned chrome and origin display must remain outside page-content control. Page scripts must not call privileged Rust methods. Engine callbacks are converted to owned typed data and checked against tab identity and navigation generation. Only HTTP and HTTPS are accepted by the current URL validation helper. External protocols require a later explicit user-mediated policy.

A renderer crash must not disable controls for unrelated tabs. An engine initialization failure must produce a shell-owned recovery surface. These are design requirements, not yet validated security guarantees.
