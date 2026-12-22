# RUSSER roadmap

This roadmap follows the 200-page RUSSER specification. Phase labels describe intended work, not completed capabilities.

## Phase 0 — decisions (prerequisite)
- [x] Target Windows x64 and Linux x86_64 recorded from project direction.
- [x] Rust-owned shell and maintained-engine boundary recorded.
- [ ] Compare system WebView, bundled maintained integration, and engine fork (fork excluded for MVP).
- [ ] Approve a backend per target OS after patch cadence, isolation, licensing, accessibility, GPU recovery, package size, and release-control review.
- [ ] Approve product/data-flow inventory, supported OS minimums, and legal/license review.

## Phase 1 — shell prototype (current)
- [ ] Desktop window and browser-owned controls: address field, back, forward, reload/stop, loading state, tabs, new/close.
- [x] Platform-independent typed navigation states and command/event boundary scaffold.
- [ ] Concrete engine adapter: create view, navigate, stop, reload, observe state.
- [ ] Per-tab navigation generations; reject stale callbacks.
- [ ] Reject unsupported schemes and explicitly mediate external protocols.
- [ ] Test HTTPS, redirects, long titles, popup attempts, slow/offline failures, and renderer termination.
- [ ] Keyboard-only and accessibility checks.

## Phase 2 — private foundation
- [ ] Separate regular/private storage partitions and ephemeral private data.
- [ ] Shell-owned origin-scoped permission prompts and revocation.
- [ ] Versioned, validated, atomic settings storage.
- [ ] Signed update metadata, package integrity, freshness/rollback checks, recovery.

## Phase 3 — core browser
- [ ] Bookmarks, history controls, downloads, session behavior, themes, and baseline search.
- [ ] Local-first browsing; no account requirement or optional telemetry by default.

## Phase 4 — content blocking
- [ ] Select a maintained filter engine and licensed lists.
- [ ] Local request evaluation, visible per-tab status, temporary site exceptions, verified list updates and rollback.

## Phase 5 — extensions (deferred)
- [ ] Only after API matrix, isolation, package verification, permissions, abuse handling, and independent tests pass.

## Phase 6 — beta hardening
- [ ] Windows/Linux test matrix, crash/update/navigation/accessibility tests, opt-in feedback, defect triage, evidence package.

## Release gates
No public release until engine/platform decisions, security and privacy review, accessibility, compatibility, update verification, and support evidence are approved. Prototype builds are not security releases.
