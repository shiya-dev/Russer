# RUSSER

RUSSER is a Rust-owned desktop browser shell for Windows x64 and Linux x86_64. It delegates HTML, CSS, JavaScript, and web-platform implementation to a maintained embedded engine; it is not a new rendering engine.

> Status: Phase 0 decisions and Phase 1 prototype scaffold. This repository does not yet contain a working browser or validated security controls.

## Project status

- [x] Product boundary and initial platform targets recorded
- [x] Phase 0 decision register started
- [x] Phase 1 crate boundaries scaffolded
- [ ] Select and validate engine integration on both platforms
- [ ] Implement desktop window and trusted browser chrome
- [ ] Implement typed engine adapter and per-tab navigation state
- [ ] Add automated UI, navigation, crash, and accessibility tests

## Workspace

- `russer-core`: platform-independent IDs, navigation states, and typed commands/events.
- `russer-engine`: narrow engine adapter contract; no raw engine objects escape this crate.
- `russer-shell`: desktop application entry point and browser-owned UI orchestration.

## Build

The initial workspace is intentionally a compileable Rust skeleton. The selected webview backend will be added only after the platform/engine decision record is approved.

```sh
cargo test --workspace
cargo check --workspace
```

## Scope discipline

Phase 1 excludes persistence, cookies/history restore, private-mode claims, extensions, content filtering, autofill, telemetry, account services, and production security claims. Do not represent any excluded capability as implemented.
