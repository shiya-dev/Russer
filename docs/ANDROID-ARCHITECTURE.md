# Android edition architecture

## Required deliverables

- Android APK for `arm64-v8a` (64-bit / `aarch64-linux-android`).
- Android APK for `armeabi-v7a` (32-bit / `armv7-linux-androideabi`).
- Shared navigation validation and browser policy from `russer-core`.
- Mobile-first browser chrome with address/search, back, forward, reload, tabs, bookmarks, history, downloads, and settings.
- Debug APK artifacts in CI; signed release APKs only after a signing/release process is configured.

## Why this is a separate runtime

The current desktop app creates child webviews with `Window::add_child` and sizes them beneath a desktop toolbar. That is not the Android activity/WebView lifecycle. Tauri uses the Android system WebView, and Android's multi-window feature is activity embedding on Android 12L+; it is not a drop-in replacement for the desktop child-webview layout.

Do not compile the desktop entry point for Android by merely adding Rust target triples. That would risk shipping an APK that does not launch or cannot browse.

## Implementation sequence

1. Keep the current Windows/Linux desktop runtime unchanged.
2. Add an Android-specific entry point and mobile UI/runtime adapter.
3. Use a native Android WebView host with lifecycle-safe tab ownership; keep URL validation and shared policy in Rust where practical.
4. Add browser-owned navigation controls and safe handling for external intents, downloads, popups, and permissions. Default-deny permissions until prompts exist.
5. Add Android CI with Java, Android SDK/NDK, Rust targets, and Gradle; build one APK per ABI.
6. Test on a 64-bit and a 32-bit Android emulator/device before marking either artifact supported.

## Release gate

An APK is not considered ready merely because Gradle produced a file. Both ABI builds must compile, install, launch, navigate to ordinary HTTPS sites, switch tabs, handle Back correctly, and preserve bookmarks/history across app restarts. CI artifacts are unsigned development builds until a proper signing configuration is established.
