# Changelog — Vesper Rust 0.4.4

## 0.4.4
- **Minimal top bar (`ui/style.css`, `src/native.rs`)**: made the slim monochrome `80 px` Minimal top bar the default layout with version pill `0.4.4` and quick Privacy & Security shield button.
- **Toolbar icon packs (`ui/view.js`, `src/profile.rs`)**: added 3 selectable icon styles in Settings → Appearance (**Fluent**, **Minimal Line**, **Soft Bold**).
- **Vesper dropdown menu (`ui/index.html`, `ui/style.css`, `ui/view.js`, `src/actions.rs`)**: replaced the top-bar Settings button with a Vesper-styled dropdown menu (New tab, Reopen closed tab, Full screen, Bookmarks, History, Downloads, Notes, Customize, Privacy & Security, Settings, Exit VESPER).
- **Home clock typography (`ui/style.css`)**: updated the start-page clock to a bolder `Segoe UI Variable Display` semibold (`600`) weight with tabular numerals.
- **Standalone installer**: `Vesper-Setup-0.4.4.exe`.

## 0.4.3
- **Startup animation (`ui/index.html`, `ui/style.css`, `ui/view.js`)**: splash logo overlay on browser launch that softly fades out (~1 s) and respects the animations/transitions setting.
- **Standalone installer (`src/bin/setup.rs`, `ui/setup.html`)**: single-file `Vesper-Setup-0.4.3.exe` (~5.2 MiB) with two-column dark UI, folder picker, Start Menu / Desktop shortcuts, Windows startup toggle, update/uninstall flow, running-instance detection and Windows Apps & Features registration (preserving user profile on uninstall).
- **Frameless rounded window & system tray (`src/native.rs`, `src/main.rs`, `src/profile.rs`)**: removed black side/bottom window borders (`edge = 0`), enabled Windows 11 rounded corners (`DWMWCP_ROUND`) and DWM shadow, and added minimize-to-tray on close (with `Open VESPER` / `Exit` tray menu, single-instance wake from tray, and a toggle in Settings → Tabs).
- **Privacy & Security (`src/security.rs`, `src/web.rs`, `src/profile.rs`, `ui/view.js`)**:
  - Windows DPAPI encryption for `profile.json` (`VSP1` format, transparent migration from plain JSON).
  - In-memory history mode (clears history on disk and stops recording new visits).
  - Windows Hello / Windows Security unlock prompt on startup and when restoring from the system tray.
  - HTTPS-Only mode (upgrades non-loopback `http://` to `https://`), BiDi URL spoofing protection, and address bar security badge (HTTPS lock, custom port / HTTP warning).
  - Separate AdBlock and Tracker blocker subresource filters (`WebResourceRequested`), WebView2 `TrackingPreventionLevel` selector (`Basic` / `Balanced` / `Strict`), background & risky executable download filter, and site permission blocks (camera, microphone, geolocation, notifications).

## 0.4.2
- **Memory Saver (`src/saver.rs`, `ui/eligible.js`)**: closes idle background WebView2 controllers in `Moderate`, `Balanced` (default) and `Maximum` modes, with accelerated thresholds when system memory load reaches 85%.
- **Safety checks**: fail-closed DOM probe (`ui/eligible.js`) protects unsent form input, contentEditable, active media, inaccessible iframes and `beforeunload` handlers; native checks protect pinned tabs, active downloads, camera/microphone/screen capture/notification tabs, popups/openers and non-GET document navigations.
- **Pinned tabs**: pin/unpin via tab context menu, compact tab styling, persisted in `profile.json`.
- **Site exceptions**: `Always keep these sites active` list in Settings → Tabs (up to 100 normalized domains, matching subdomains).
- **Discarded tab indicator & scroll restore**: optional dashed ring on discarded tabs (`rings` preference) and automatic scroll restoration after reload.
- **Benchmarks & tests**: added `saver` and `saver50` trials in `src/bench.rs` and `tests/memory.ps1`, plus unit tests for host normalization, exception matching and profile compatibility.

### Fixed in 0.4.2
- Unknown `saver` mode values in `profile.json` now fall back to `Balanced` instead of resetting the whole profile.
- Reset `unsafe_request` (non-GET) flag when a new document navigation starts.
- Keep DOM tab order synchronized in `ui/view.js` when pinning or discarding tabs.
