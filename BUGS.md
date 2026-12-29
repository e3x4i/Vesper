# Rust 0.4.1 Fix 1

## Blank window on launch

Reproduced with the initial preview and a new synthetic profile. The shell intercepted its own NavigateToString call. WebView2 supplied a data URI at NavigationStarting, while the application allowed only about:blank. The request was cancelled before the first UI message.

The shell now intercepts a fixed local document request and serves its embedded HTML from an in-memory stream. Navigation and message checks use that same URL. A startup timeout reports failure if the document never becomes ready. The homepage appeared in the release executable with its wallpaper, toolbar, clock, search and four shortcuts. The test build verified the settings controls, local navigation, form retention after sleep, bookmark, history and reopening a closed tab.

## Remaining limits

- The profile and process lock are independent of earlier builds. No user data was migrated.
- The WPF appearance is implemented in a dedicated WebView2 document. Text metrics, blur, character motion and transitions may differ from WPF. The UI controller remains resident when tab preloading is off.
- External sign-in, downloads, camera, microphone, streaming, multiple displays and long sessions were not covered. A permission request may keep a tab awake even if denied.
- The form and timer tests cover a simple local page. See [memory observations](PERFORMANCE.md) for limits.
- Restart restores addresses, not live page state. This build is unsigned.
