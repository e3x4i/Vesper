# Vesper changelog

## [0.6.5] - 2027-01-01

### What's new

- **Saved logins right below the field.** Click a username or password field on a matching HTTPS sign-in page. Vesper lists your saved usernames, even if there is only one. Choose an account with the mouse or arrow keys and Enter, then confirm with Windows Hello to fill both fields. Passwords stay hidden in the list.
- **20-second retry window.** If a site clears the form, select the same account again in the same tab and on the same site without another prompt. The timer starts after successful verification. Retrying does not extend it.
- **Flexible account list.** Each login gets its own row. The menu grows to fit the available space and can open above the field when there is more room there.

### Fixes

- **Overlapping suggestions.** Vesper suppresses Chromium form-history suggestions on recognized login fields, so previously typed usernames no longer compete with saved accounts.
- **Unnecessary scrolling.** Removed the scrollbar that appeared even for a single login and the six-row height limit. Longer lists remain accessible by wheel or keyboard.
- **Site matching.** Newly saved and imported logins retain the full hostname and non-default port. Autofill checks the HTTPS origin and skips hidden fields, registration forms marked with `new-password` and forms that submit to another origin.
- **Zen Sidebar alignment.** The address bar now stays centered across the entire window in both expanded and compact modes.
- **Windows icon.** The launcher now embeds the Vesper logo, so Windows can display it in File Explorer, on the taskbar and in the system tray.

## [0.6.4] - 2026-12-31

### What's new

- **Zen Sidebar.** Choose Top Bar or Zen Sidebar in Settings → Appearance → Navigation layout. Switch between full and compact views with **Ctrl+Alt+S**, browse recent history and clear inactive unpinned tabs in one click.
- **Essentials.** Right-click a tab to keep up to 12 favorite sites at the top of the sidebar, separate from open tabs.
- **Search individual settings.** Press **Ctrl+,** and type `navigation layout`, `browser theme`, `toolbar icons` or a shortcut. Matching controls stay editable right in the results.
- **Live settings window.** A light blur keeps the current page visible behind Settings without pausing it. Opening the window, switching sections and changing toggles now have optional animations.
- **Custom keyboard shortcuts.** Rebind browser commands in Settings → Shortcuts. Reset one shortcut with Backspace while recording or restore all defaults.
- **Downloads.** Follow progress in the toolbar panel, pause, resume or cancel a transfer, clear finished entries or delete a downloaded file. A short animation points to the Downloads button when a transfer starts.
- **Quick panels.** History, bookmarks and downloads open next to their toolbar or sidebar buttons. Remove individual history entries and bookmarks directly from the panels.
- **Password import.** Import compatible CSV files from the unlocked password vault. Vesper checks site addresses before saving entries.

### Fixes

- **Settings and navigation.** Fixed the first-open layout jump, missing transitions and switches that snapped into place. The shield opens Privacy & Security, Esc dismisses the front panel first and leaving Shortcuts stops key capture.
- **Tabs.** Fixed drag targets around pinned tabs and closed Chromium instances that finished starting after their tabs had already been removed.
- **Search and input.** Fixed stale results and missing focus after settings changes, improved shortcut handling across keyboard layouts and prevented duplicate submissions from the address bar.
- **Passwords.** The vault list now loads metadata only. Revealed passwords hide after 30 seconds or when leaving the section. Fill checks the active HTTPS site before entering credentials.
- **Browser commands and files.** Restricted internal commands to the browser interface, tightened script loading rules and checked download identifiers and file paths before deletion.
- **Appearance and motion.** Fixed icon fallbacks, invalid accent color input and compact layouts. Reduced unnecessary tab layout work and background animation updates. Interface effects respect reduced motion.
- **Memory Saver.** Removed the unavailable Freeze option from the selector. Choose Balanced for automatic unloading of inactive tabs.

## [0.6.3] - 2026-12-30

### Added
- **Default Browser & External Link Handoff**: Register Vesper in Windows Default Apps from **Settings → Home → Set as default**; external `http`/`https` links from Telegram, Discord, and other apps open in a new tab inside the running Vesper window via `WM_COPYDATA`.
- **Web Page Right-Click Context Menu**: *Open link in new tab*, *Open link in Incognito window*, *Copy link address*, *Open / Save / Copy image*, and *Search web for "…"* for selected text.
- **Tab Audio Indicator & 1-Click Mute**: Tabs playing audio or video display a speaker icon; click it directly to mute/unmute without switching tabs.
- **1-Click In-Browser Updater**: Clicking the green **Update available** item in the Vesper menu downloads the latest lightweight `Vesper-Setup-*.exe` to `%TEMP%`, launches it, and closes Vesper cleanly for seamless updating.
- **Optional Bookmarks Bar (`Ctrl+Shift+B`)**: Toggleable slim bar below the address bar (off by default to preserve minimalism; middle-click opens in a new tab).
- **Search Open Tabs (`Ctrl+Shift+A`)**: Instant filter over all open tabs with quick switch and close buttons.
- **Middle-Click Tab Close**: Click any tab with the mouse wheel to close it immediately.
- **Clear Browsing Data**: Selective clearing of browsing history & recent searches, cookies (`cef_cookie_manager_t::delete_cookies`), and cache in **Settings → Privacy & Security**.
- **Report a Bug**: Quick link to `https://e3x4i.cc/crash-logs` inside the Vesper menu.

### Fixed
- **Critical Crash Fix (`0x80000003` / `0xC0000005`)**: Zero-initialized the `elems[8]` array passed to CEF `post_data_t::get_elements` in IPC handling, eliminating random `libcef.dll` crashes during UI interactions.

## [0.6.2] - 2026-12-30

### Added
- **Smart Omnibox & Start-Page Search Suggestions**: Recent search queries and visited/bookmarked sites appear in both the top address bar (floating over live pages via native Win32 popup) and the start-page search box, with translucent inline autocomplete (`Tab` / `→` to complete, `↓` / `↑` to navigate, `Enter` to open, one-click delete).
- **Password Autofill & Chrome-style Autosave Card**: Automatic top-right dropdown card prompts to save or update credentials on HTTPS/localhost logins (with editable username and local DPAPI encryption), plus one-click autofill from **Settings → Passwords**.
- **Find in Page (`Ctrl+F`)**: Native CEF find bar with live match counter (`active / total`), next/previous navigation, and `Esc` dismiss.
- **Incognito Window (`Ctrl+Shift+N`)**: Isolated temporary profile (`--incognito`) automatically deleted on exit, with green `Incognito` pill badge.
- **Floating Native Popups (`WS_POPUP`)**: The Vesper menu (`☰`), Save Password card, and address bar suggestions float above the active tab with Windows 11 rounded corners & shadow without hiding or pausing active video/streams.
- **Tab Drag & Drop Reordering**: Reorder tabs directly in the tab strip.
- **Enhanced Downloads (`Ctrl+J`)**: Live progress bar, active green indicator dot on the toolbar button, and **Open** / **Show in folder** actions.
- **Chrome & Edge Bookmarks Importer**: One-click import inside the Bookmarks panel.
- **Background Update Check**: Silent WinHTTP check against GitHub Releases showing a green **Update available** item in the Vesper menu when a newer release exists.

### Fixed
- **Restored Active Tab Loading**: On restart, the last active tab now loads immediately on launch without needing to switch to another tab and back.
- **Memory Saver in CEF 158**: Removed the redundant `!document.hidden` check in `eligible.js` (Rust already verifies `i != self.at` before and after probing), fixing background tab discarding (`189.5 MiB` after 20 tabs, `248.1 MiB` after 50 tabs).
- **Zero-Flicker Overlays**: Added native `PrintWindow` + GDI+ page snapshots with `panel_ready` synchronization for full-screen Settings and side drawers.

## [0.6.1] - 2026-12-30

### Changed
- **Lightweight Online Installer (Vesper-Setup-0.6.1.exe, 2.67 MiB)**: Reduced installer download size from 180.4 MiB to **2.67 MiB** (68x smaller). Downloads Vesper-0.6.1-win64.zip over HTTPS via native WinHTTP with live progress, verifies its embedded SHA-256 hash using Windows CNG (crypt.dll), and extracts automatically. Offline/portable archive Vesper-0.6.1-win64.zip is also attached to the release.
## [0.6.0] - 2026-12-29

### Added
- **Password Manager with Windows Hello**: Local DPAPI-encrypted password vault (ault.dpapi) unlocked via native WinRT UserConsentVerifier ("Making sure it's you" PIN / biometrics, matching Chrome/Edge). Includes search, add/edit/delete, 18-character password generator, one-click copy, and auto-lock on close.
- **Redesigned Settings**: Spacious glass modal (940×660), SVG sidebar navigation with active indicator, section descriptions, and 2-column shortcuts grid.
- **4 Themes (2 Dark · 2 Light)**: Graphite (Dark), Obsidian (Dark), Cloud (Light), and Alabaster (Light).
- **4 Animated Start-Page Scenes**: Signature **Mist** plus newly imported **Ember** (embers & snow), **Paper** (floating petals), and **Veil** (mist & birds), replacing Eclipse.
- **Movable Start Page Layout**: Visual Left / Center / Right selectors in Settings → Home for both the **Search Bar** and **Clock**.
- **Upgraded Native Installer (Vesper-Setup-0.6.0.exe)**: Automatic Install / Update / Repair modes (detects existing 0.4.4 / 0.5.0 installations), folder picker (Change), vector Vesper logo over smooth gradient, and 100% completion checkmark.
## 0.5.0 — Native CEF (Stable)

### What changed since 0.5.0 pre-release
- **Chromium process sandbox enabled (`no_sandbox = 0`)**: switched to official CEF 158.0.7 Bootstrap (`VesperCEF.exe` + `VesperCEF.dll` exporting `RunWinMain`) so the browser and all renderer/GPU/utility subprocesses run inside Windows Chromium sandbox.
- **Global keyboard shortcuts on websites**: added `cef_keyboard_handler_t::on_pre_key_event` so `Ctrl+T/W/L/R/,/Tab/1–9/Shift+T/Shift+O/H/D/J/+-0`, `Alt+←/→/Home/D/F4` and `F5/F6/F11/Esc` work reliably while focused inside web pages.
- **Site favicons & media protection**: added `on_favicon_urlchange` (real site icons on tabs) and `on_media_access_change` (protects active camera/microphone tabs from unloading).
- **Memory Saver DOM protection & scroll restore**: ported `ui/eligible.js` with a per-probe secret nonce so tabs with unsent form values, `contentEditable`, active `<audio>`/`<video>` or `beforeunload` are never unloaded, and scroll position `[x, y]` is restored on reload.
- **Tracking prevention levels (`Basic / Balanced / Strict`)**: `Balanced` and `Strict` now send `DNT: 1` and `Sec-GPC: 1` headers, and `Strict` blocks an extended set of tracker/pixel domains.
- **Unit tests & MIT License**: added 6 Rust unit tests (`src/tests.rs`) and `LICENSE` (MIT).

### Core 0.5.0 highlights
- Embeds Chromium 158.0.8127.108 through native CEF 158.0.7 via a C bridge — zero Edge WebView2, CefSharp or .NET runtime dependencies.
- Includes the full Vesper 0.4.4 UI: Minimal `80 px` top bar, 3 toolbar icon packs (`Fluent`, `Minimal Line`, `Soft Bold`), Vesper dropdown menu, bold start-page clock, startup splash animation, live wallpapers, frameless rounded Windows 11 window and system tray.
- Privacy & Security: Windows DPAPI profile encryption, in-memory history, Windows Hello unlock, HTTPS-Only, BiDi URL spoofing protection, AdBlock & Tracker blockers, download filter and site permission controls.
- Standalone native SFX installer **Vesper-Setup-0.5.0.exe** (180.2 MiB, zero Edge/WebView2). Uses a separate profile at `%LOCALAPPDATA%\VesperCef050` so 0.4.4 remains untouched.

### Test results
- `.\build.ps1 -Check -Setup`: 6/6 Rust unit tests OK, `node --check` (`view.js`, `eligible.js`) OK, sandboxed CEF `smoke` test OK (`first=67 ms`), SFX installer `--test-install` / `--test-uninstall` OK.
- Memory Saver benchmarks (full HTML UI): **83.1 MiB** (1 tab), **133.0 MiB** (20 tabs, 18 unloaded, reload 39 ms), **184.1 MiB** (50 tabs, 48 unloaded, reload 40 ms). [Full comparison](COMPARISON.md).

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
