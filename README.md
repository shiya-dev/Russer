# RUSSER

RUSSER is a Rust-owned desktop browser for Windows x64 and Linux x86_64. It uses the platform web engine through Tauri/Wry rather than implementing a new HTML renderer.

## Functional browser MVP

- Browser-owned address bar, tab strip, and navigation controls
- Independent website webviews per tab
- HTTP/HTTPS navigation and DuckDuckGo search for text queries
- Back, forward, reload, and stop
- Persistent bookmarks, browsing history, and homepage setting
- Download destination handling, completion feedback, recent-download list, and downloads-folder shortcut
- Popup windows denied; unsupported top-level URL schemes rejected
- Privileged Rust commands reject calls from website webviews
- Fixed-height chrome with responsive content bounds
- Ctrl+L focuses the address bar even when a website has focus

**Compilation and runtime validation are still pending.** The repository does not yet claim production-grade browser security or complete feature parity between Windows WebView2 and Linux WebKitGTK.

## Architecture

- `russer-core`: platform-independent navigation types.
- `russer-engine`: narrow engine adapter contract.
- `src-tauri`: desktop runtime and Rust browser commands.
- `ui`: trusted local browser chrome.

## Build

Install the Tauri platform prerequisites first.

Linux requires GTK 3 and WebKitGTK 4.1 development packages, plus the usual compiler, SSL, and system tray dependencies. Then run:

```sh
cargo test --workspace
cargo run -p russer-desktop
```

Windows requires the Rust MSVC toolchain and the WebView2 Runtime.

## Not implemented yet

Private browsing, isolated profiles, extensions, password storage, sync, content blocking, signed automatic updates, and browser-owned site permission prompts are not implemented. Do not rely on this development build for sensitive browsing until its IPC boundary, storage isolation, permission mediation, and update path have been independently reviewed.
