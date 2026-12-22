# RUSSER security and data boundary

## Implemented in the functional MVP branch

- The browser chrome is a local application webview labeled `chrome`.
- Each website is rendered in a separate child webview labeled `tab-N`; websites are not loaded inside the chrome document.
- Every privileged Rust command checks the invoking webview label and rejects calls unless the caller is `chrome`.
- Website top-level navigation accepts HTTP and HTTPS only.
- Popup/new-window requests are denied rather than opening uncontrolled windows.
- Site permission requests are denied until a browser-owned permission prompt and revocation flow exist.
- The address bar and tab UI remain outside website document control.
- Bookmarks, history, and homepage settings are stored in the application's data directory.
- Downloads are directed to the user's download directory and use sanitized filename components.

## Important limitations

- Website tabs currently share the underlying webview profile/storage context. No private or per-profile isolation is implemented.
- Site permission prompts and persistent permission decisions are not implemented as browser-owned policy.
- External protocol handling is rejected; no external application is launched from a page.
- Renderer crash recovery, process isolation guarantees, content blocking, extension isolation, signed updates, and independent security review are not complete.
- The Tauri multi-webview API is marked unstable. Pin and test the exact runtime versions before shipping.
- WebView2 on Windows and WebKitGTK on Linux have different behavior and patch schedules.

## Data behavior

No account, telemetry, remote suggestions, password manager, autofill, or sync service is included. Browsing history is retained locally (up to 500 entries) until cleared from the History control. Bookmarks and homepage settings are retained locally. Website cookies and site storage follow the underlying webview engine's normal profile behavior.

Do not describe this branch as private browsing or a production-hardened security browser.
