# Vesper changelog

## 0.5.0 — Native CEF preview

> [!WARNING]
> This preview runs with the Chromium process sandbox disabled. Use it only for controlled tests with trusted local pages. Avoid personal accounts and untrusted websites. [Vesper 0.4.4](https://github.com/e3x4i/Vesper/releases/tag/v0.4.4) remains the stable release.

### What changed

- Vesper now embeds Chromium 158.0.8127.108 through native CEF 158.0.7. Rust manages windows and tabs through a C bridge. The Windows x64 installer bundles Chromium and requires no Edge WebView2, CefSharp or .NET runtime.
- The CEF build brings over the HTML interface, themes, toolbar icons, wallpapers, bookmarks, notes, history, downloads and system tray controls.
- Privacy settings include DPAPI profile encryption, Windows Hello, HTTPS-only mode, tracker filtering and download restrictions.
- Memory Saver unloads inactive pages while keeping pinned tabs and excluded sites available. Select an unloaded tab to reload it. The Freeze option is visible but does not yet pause scripts in this build.

### Installing alongside 0.4.4

Run **Vesper-Setup-0.5.0.exe** (178.2 MiB). Vesper uses a separate profile at `%LOCALAPPDATA%\VesperCef050`. Your 0.4.4 profile stays in place. Bookmarks, settings and sessions do not migrate automatically.

### Test results

Earlier local benchmarks measured **474–499 ms** from startup to the first page. A fresh smoke test of the repository build measured **728 ms** overall and **43–48 ms** for subsequent tabs. Memory Saver kept the active and pinned tabs loaded in both runs.

| Tabs | Resident memory before unloading | Five seconds later | Reload |
| --- | ---: | ---: | ---: |
| 20 | 332.0 MiB | 133.0 MiB | 39 ms |
| 50 | 698.6 MiB | 184.1 MiB | 40 ms |

The CEF build used more resident memory with all 50 tabs active than the Rust WebView2 0.4.2 baseline, and less after unloading. These are synthetic results, not measurements of live websites. [Full comparison](https://github.com/e3x4i/Vesper/blob/v0.5.0/COMPARISON.md).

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
