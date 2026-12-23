# RUSSER roadmap

## Functional browser MVP — active implementation
- [x] Rust workspace and typed navigation contract
- [x] Tauri 2 / Wry desktop runtime for Windows and Linux
- [x] Local browser chrome separated from per-tab website webviews
- [x] HTTP/HTTPS address navigation
- [x] Removed hardcoded DuckDuckGo search and homepage fallback
- [ ] RUSSER Search: local Rust full-text index, crawler, ranking, and results UI
- [x] Multi-tab create, switch, close, and per-tab navigation
- [x] Back, forward, reload, and stop controls
- [x] Persistent bookmarks and recent browsing history with clear-history action
- [x] Persistent homepage setting and Home control
- [x] Download destination handling, completion notification, local download history, and downloads-folder shortcut
- [x] Privileged Rust commands restricted to the trusted chrome webview
- [x] Popup windows and site permission requests denied by default; unsupported top-level URL schemes rejected
- [x] Resizable chrome region with responsive content bounds and expandable panel layout
- [x] Ctrl+L focuses and selects the address bar from a website tab
- [x] Expandable bookmark, history, download, settings, and Find panels inside the browser chrome
- [x] Non-blocking manager controls with empty states, open/remove actions, clear-history/download-list actions, and homepage editing
- [x] Keyboard focus and Escape handling for browser panels; no blocking JavaScript prompts in desktop chrome
- [x] Branded RUSSER new-tab start surface with website address entry, recent pages, and saved bookmarks
- [x] Browser-owned full-content-area new-tab surface; website tabs are moved out of view and restored when the surface closes
- [x] Explicit search-not-ready copy on the start surface; no third-party search fallback
- [ ] Compile and runtime validation on Windows and Linux
- [x] Page-focused Ctrl+L and Ctrl+F shortcuts; toolbar shortcuts for tabs, bookmarks, history, downloads, reload, and close
- [ ] Popup-to-tab handling and full download manager
- [ ] Navigation error pages, renderer crash recovery, and accessibility tests
- [ ] Independent review of IPC, permission mediation, and storage behavior

## Android edition
- [x] Android-specific browser runtime and mobile-first UI using the native WebView
- [x] Release configuration for ARM64 (`arm64-v8a`) and ARM32 (`armeabi-v7a`) APKs, plus a universal APK
- [x] CI release signing and APK signature verification (verified in a previous successful run)
- [x] Removed the Android DuckDuckGo fallback; search text waits for RUSSER Search integration
- [ ] Android install, launch, navigation, tab, persistence, and lifecycle tests on both ABIs

## RUSSER Search (native Rust)
- [x] SQLite FTS5-backed local search index crate
- [ ] HTML extraction and bounded crawler with robots.txt support
- [ ] Browser-owned results page and address-bar integration
- [ ] Crawl scheduling, index management, and privacy controls

## Browser foundation
- [ ] Per-profile storage isolation and explicit private-session lifecycle
- [ ] Shell-owned origin-scoped camera, microphone, location, notification, and clipboard prompts
- [ ] Versioned, validated settings and atomic persistence across platforms
- [ ] Signed update metadata, package integrity, freshness/rollback checks

## Core browser
- [ ] Full history and bookmarks managers, download manager
- [ ] Search provider settings, full-screen browser-owned home/new-tab page, themes, accessibility
- [ ] Optional local content blocking with verified list updates

## Later
- [ ] Extension API only after isolation, verification, permission, and abuse controls
- [ ] Sync only after a privacy and account design review
- [ ] Windows/Linux beta hardening, reproducible releases, and support process

A feature is done only after tests pass on both target operating systems. A development build is not a production security release.
