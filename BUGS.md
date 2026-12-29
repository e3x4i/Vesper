# Known limitations — Vesper Rust 0.4.2

- **Back/forward history of discarded tabs**: closing a WebView2 controller discards its in-tab navigation stack. Returning to a discarded tab reloads the current URL and restores scroll position, but Back/Forward history for that tab starts fresh.
- **Cross-origin iframes**: `ui/eligible.js` fails closed when a page contains an inaccessible cross-origin iframe, so such tabs stay live instead of risking data loss.
- **Unsigned preview**: executable is unsigned and uses an isolated profile (`%LOCALAPPDATA%\VesperRust042`).
