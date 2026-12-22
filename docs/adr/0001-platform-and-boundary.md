# ADR-0001: Initial platform and architecture boundary

- Status: Accepted as project direction; detailed platform support gates remain open.
- Date: 2026-12-22

## Decision

Target Windows x64 and Linux x86_64. Implement browser-owned UI, navigation orchestration, profiles, settings, permission mediation, filtering policy, downloads coordination, and update orchestration in Rust. Delegate HTML/CSS/JavaScript and web-platform implementation to a maintained embedded engine.

## Rationale

The project owner explicitly selected Windows and Linux. A Rust-owned shell with a maintained engine is the architecture defined by the RUSSER specification. The project will not fork or author a rendering engine for MVP.

## Consequences

- Engine backend may differ by OS; cross-platform behavior must be verified, not assumed.
- The adapter API must hide backend-specific objects and expose owned typed events only.
- Each OS needs documented minimum versions, accessibility tests, sandbox/process review, patch ownership, and packaging/license review.
- No claim of equivalent security or compatibility is made until both platform matrices pass.
