# ADR-0002: Embedded engine backend selection

- Status: Proposed — implementation blocked pending evidence.
- Date: 2026-12-22

## Candidates

1. System-provided WebView integration: likely smaller distribution and OS-managed engine updates, but Windows and Linux use different underlying engines and versions; parity and update ownership differ.
2. Bundled maintained engine integration: potentially more consistent engine version control, but larger packages, redistribution obligations, security patch ownership, and update infrastructure.
3. Engine fork: excluded from MVP because it creates disproportionate maintenance and security patch responsibility.

## Required evidence before approval

Compare Windows and Linux candidates for embedding API maturity, process isolation and sandbox controls, site isolation, security update cadence, accessibility, GPU recovery, package size, license/redistribution, extension hooks, version reporting, and operational patch ownership. Run representative navigation, crash recovery, accessibility, origin isolation, and compatibility tests.

## Current implementation rule

Do not add a concrete engine dependency or claim a working embedded browser until this decision is approved. Keep `russer-engine` as the narrow adapter boundary.
