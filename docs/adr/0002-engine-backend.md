# ADR-0002: Embedded engine backend selection

- Status: Superseded for MVP by ADR-0003; platform validation remains open.
- Date: 2026-12-22

## Candidates considered

1. System-provided WebView integration: smaller distribution and OS-managed engine updates, but Windows and Linux use different underlying engines and versions.
2. Bundled maintained engine integration: potentially more consistent version control, but larger packages, redistribution obligations, security patch ownership, and update infrastructure.
3. Engine fork: excluded from MVP because it creates disproportionate maintenance and security patch responsibility.

## MVP decision

Use Tauri 2 / Wry. Windows uses WebView2; Linux uses WebKitGTK. Keep the engine integration behind a narrow browser-owned boundary. Do not fork either engine.

## Required validation before release

Compare the actual Windows and Linux runtime behavior for patch cadence, process isolation, sandbox controls, accessibility, GPU recovery, package size, licensing, version reporting, and operational patch ownership. Run navigation, crash recovery, permission, and compatibility tests on both operating systems.

This decision selects the implementation path; it does not certify the engines as equivalent or establish production security.
