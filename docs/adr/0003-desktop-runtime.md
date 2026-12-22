# ADR-0003: Desktop runtime and real web content

- Status: Accepted for the first functional MVP implementation
- Date: 2026-12-22

## Decision

Use Tauri 2 with its Wry runtime and multi-webview child API. Browser chrome is a local trusted webview; each website is rendered in a separate child webview. Windows uses WebView2 and Linux uses WebKitGTK through Wry.

## Constraints

The multi-webview API is marked unstable by Tauri. Pin compatible minor versions before release and test both operating systems. The underlying engines differ, so compatibility and security behavior must be measured independently. The website webviews deny popup windows and permit only HTTP/HTTPS navigation.

## MVP functionality

- Separate local chrome and per-tab website webviews.
- HTTP/HTTPS navigation, tabs, back, forward, reload, stop.
- Persistent bookmarks and download destination handling.
- No private browsing, extensions, sync, password manager, or production update system.
