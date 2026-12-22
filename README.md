# RUSSER

RUSSER is a Rust-owned desktop browser for Windows x64 and Linux x86_64. It uses the platform web engine through Tauri/Wry rather than implementing a new HTML renderer.

## Current implementation

This branch contains the first functional browser MVP implementation:

- Browser-owned address bar, tab strip, and navigation controls
- Independent website webviews per tab
- HTTP/HTTPS navigation and DuckDuckGo search for text queries
- Back, forward, reload, and stop
- Persistent bookmarks and recent browsing history
- Download destination handling and downloads-folder shortcut
- Popup windows denied; unsupported top-level URL schemes rejected
- Privileged Rust commands reject calls from website webviews

**Build and runtime validation are still pending.** The repository does not yet claim production-grade browser security or complete feature parity between Windows WebView2 and Linux WebKitGTK.

## Architecture

- `russer-core`: platform-independent navigation types.
- `russer-engine`: narrow engine adapter contract.
- `src-tauri`: desktop runtime and Rust browser commands.
- `ui`: trusted local browser chrome.

## Linux build dependencies

Install the Tauri Linux prerequisites, including GTK/WebKitGTK development packages, then run:

```sh
cargo test --workspace
cargo run -p russer-desktop
```

On Windows, install the Rust MSVC toolchain and ensure the WebView2 Runtime is available.

## Deliberately not shipped yet

Private browsing, extensions, password storage, sync, content blocking, signed automatic updates, and persistent permission grants are not implemented. Do not rely on this development build for sensitive browsing until its IPC boundary, storage isolation, permission mediation, and update path have been independently reviewed.
