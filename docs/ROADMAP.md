# RUSSER roadmap

## Functional browser MVP — active
- [x] Rust workspace and typed navigation contract
- [x] Tauri 2 / Wry desktop runtime for Windows and Linux
- [x] Local browser chrome separated from website webviews
- [x] HTTP/HTTPS address navigation and DuckDuckGo text search
- [x] Multi-tab create, switch, close, and per-tab navigation
- [x] Back, forward, reload, and stop controls
- [x] Persistent bookmarks and recent browsing history
- [x] Download destination handling and downloads-folder shortcut
- [x] Restrict privileged browser commands to the local chrome webview
- [x] Deny popup windows and non-HTTP(S) top-level navigation
- [ ] Compile and runtime validation on Windows and Linux
- [ ] Correct fixed-height chrome/content layout across window resizing
- [ ] Browser shortcuts while focus is inside website content
- [ ] Popup-to-tab handling and full download manager UI
- [ ] Better navigation errors, crash recovery, and accessibility tests
- [ ] Review WebView IPC boundary and per-site permission prompts

## Browser foundation
- [ ] Per-profile storage isolation and explicit private-session lifecycle
- [ ] Shell-owned origin-scoped camera, microphone, location, notification, and clipboard prompts
- [ ] Versioned, validated settings and atomic persistence
- [ ] Signed update metadata, package integrity, freshness/rollback checks

## Core browser
- [ ] History search/clear, full bookmarks manager, download manager
- [ ] Search provider settings, home/new-tab page, themes, accessibility
- [ ] Optional local content blocking with verified list updates

## Later
- [ ] Extension API only after isolation, verification, permission, and abuse controls
- [ ] Sync only after a privacy and account design review
- [ ] Windows/Linux beta hardening, reproducible releases, and support process

A feature is done only after tests pass on both target operating systems. A development build is not a production security release.
