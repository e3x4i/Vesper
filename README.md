# Vesper 0.6.5 В· Native CEF

Vesper is a lightweight Windows x64 browser built with Rust and Chromium Embedded Framework (CEF). The 2.7 MiB online installer downloads Chromium 158 (verified via embedded SHA-256) with the Windows process sandbox enabled вЂ” no Microsoft Edge WebView2 dependency. The interface is in English.

**[Website (e3x4i.cc/vesper)](https://e3x4i.cc/vesper)** В· **[Download Vesper 0.6.5](https://github.com/e3x4i/Vesper/releases/tag/v0.6.5)** В· [All Releases](https://github.com/e3x4i/Vesper/releases) В· [Changelog](CHANGELOG.md) В· [Benchmarks](COMPARISON.md) В· [MIT License](LICENSE)

![Vesper home page with the Mist scene](docs/images/home-065.png)

## New in 0.6.5

- The refreshed Windows build supports H.264 video and AAC audio. If you already have 0.6.5, close Vesper (including the tray icon), download the latest installer above and choose **Repair VESPER**. The version number is unchanged.

- Click a username or password field on a matching HTTPS login page. Pick a saved username, then confirm with Windows Hello to fill both fields. Use the arrow keys and Enter to choose an account, or Esc to close the list.
- Retry the same account in the same tab on the same HTTPS origin within 20 seconds of verification without another prompt.
- The Zen address bar stays centered across the full window with either sidebar width. The Windows launcher now includes the Vesper icon.

## Start Vesper

Run **Vesper-Setup-0.6.5.exe**. The native Win32 online installer downloads `Vesper-0.6.5-win64.zip` over HTTPS, verifies its SHA-256 checksum, and supports **Install**, **Update** (automatically detecting existing installations while preserving your profile), **Repair**, and **Uninstall**, with custom folder selection (**Change**). An offline/portable zip is also attached to every release.

Click **+** to open a new tab or drag tabs left/right to reorder them. Both the top address bar and start-page search show recent searches and visited sites with translucent inline autocomplete (**Tab** / **в†’** to complete, **в†“** / **в†‘** to pick). Right-click a shortcut to edit it or middle-click to open it in a new tab.

![Vesper smart search suggestions and inline autocomplete](docs/images/search-065.png)

## Make it yours

Press **Ctrl+,** (or open the Vesper dropdown menu) to open the redesigned Settings.

![Redesigned Appearance settings with 4 themes, icon packs, and accent colors](docs/images/appearance-065.png)

- **4 Themes (2 Dark В· 2 Light)** вЂ” Choose **Graphite**, **Obsidian**, **Cloud**, or **Alabaster**, set a custom hex accent color, and pick **Fluent**, **Minimal Line**, or **Soft Bold** toolbar icons.
- **4 Animated Start-Page Scenes** вЂ” Switch between **Mist** (dark), **Ember** (dark, glowing embers & snow), **Paper** (light, floating petals), and **Veil** (light, drifting mist & birds), or import your own PNG, JPG, JPEG, GIF, or WebP.
- **Movable Start Page Layout** вЂ” Independently align both the **Search bar** and **Clock** to **Left**, **Center**, or **Right** in **Settings в†’ Home**.

| Ember В· Obsidian Dark | Paper В· Cloud Light | Veil В· Alabaster Light |
| :---: | :---: | :---: |
| ![Ember](docs/images/ember-065.png) | ![Paper](docs/images/paper-065.png) | ![Veil](docs/images/veil-065.png) |

## Password Manager & Privacy

- **Password Manager (Windows Hello + DPAPI)** вЂ” Open **Settings в†’ Passwords** (or **Menu в†’ Passwords**). Credentials are stored locally in `vault.dpapi`, encrypted with Windows DPAPI, and unlocked via native WinRT **Windows Hello** (PIN, fingerprint, or face). Includes automatic **Save / Update password** dropdown prompt on login forms, one-click **Autofill**, search, add/edit/delete, an 18-character password generator, and automatic lock when Settings closes.
- **Everyday Browser Essentials** вЂ” **Default browser** registration + external link handoff (Telegram/Discord links open in a new tab), **Right-click context menu** (open link/image in new tab or Incognito, copy/save image, search selected text), **Tab audio indicator** with 1-click Mute/Unmute, **1-click in-browser updater**, optional **Bookmarks bar** (`Ctrl+Shift+B`), **Search open tabs** (`Ctrl+Shift+A`), middle-click tab close, **Find in page** (`Ctrl+F`), **Incognito window** (`Ctrl+Shift+N`), **Drag & Drop tab reordering**, **Chrome / Edge bookmark importer**, **Clear browsing data** (history, cookies, cache), and enhanced **Downloads** (`Open` / `Show in folder`).
- **Privacy & Security** вЂ” Windows DPAPI profile encryption, Windows Hello browser lock, HTTPS-Only mode, BiDi URL spoofing protection, built-in AdBlock & Tracker blocking (`Basic / Balanced / Strict` + DNT / Sec-GPC), risky executable download guard, and per-session site permission controls.

![Vesper Password Manager protected by Windows Hello](docs/images/passwords-065.png)

## Keep tabs ready

Right-click a tab to pin it. Pinned tabs stay compact on the left and are protected from automatic unloading. For sites you always want running, add the domain under **Settings в†’ Tabs & Memory в†’ Always keep these sites active**. Subdomains are included.

**Memory Saver** unloads inactive background tabs. An unloaded tab stays in the tab strip with a dashed ring around its icon. Select it to reload the page and restore your scroll position.

| Mode | Normal inactivity limit | At 85% system memory use or higher |
| --- | --- | --- |
| Off | No automatic unloading | Same |
| Moderate | Unload after 60 minutes | 15 minutes |
| **Balanced (default)** | **Unload after 30 minutes** | **5 minutes** |
| Maximum | Unload after 10 minutes | 1 minute |

Vesper runs a fail-closed DOM probe (`eligible.js`) before unloading a background tab to protect unsent form input, `contentEditable` fields, active audio/video, `beforeunload` handlers, and inaccessible iframes.

## Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| New tab / close tab / reopen last closed tab | Ctrl+T / Ctrl+W / Ctrl+Shift+T |
| New Incognito window | Ctrl+Shift+N |
| Find in page | Ctrl+F |
| Search open tabs | Ctrl+Shift+A |
| Toggle bookmarks bar | Ctrl+Shift+B |
| Next / previous tab | Ctrl+Tab / Ctrl+Shift+Tab |
| Focus the address bar | Ctrl+L |
| Reload / reload without cache | Ctrl+R / Ctrl+Shift+R |
| Bookmark page / open bookmarks | Ctrl+D / Ctrl+Shift+O |
| History / downloads | Ctrl+H / Ctrl+J |
| Zoom in / out / reset | Ctrl+Plus / Ctrl+Minus / Ctrl+0 |
| Full screen | F11 |
| Open settings | Ctrl+, |
| Toggle compact Zen Sidebar | Ctrl+Alt+S |

## Local data

Vesper stores its profile in `%LOCALAPPDATA%\VesperCef050` (`profile.json`, `vault.dpapi`, and the `CefCache` subfolder). Previous WebView2 0.4.x profiles remain untouched in `%LOCALAPPDATA%\VesperRust042`.

## Build from source

Use Windows x64, Rust stable (MSVC), Visual Studio C++ Build Tools with the Windows SDK, and Node.js. The test observer also requires Roslyn.

1. Extract the [cef.sdk 158.0.7 NuGet package](https://www.nuget.org/packages/cef.sdk/158.0.7) into `.build\cef_sdk`. Check for `CEF\include` and `CEF\x64\release\libcef.lib` inside it.
2. Run `.\prepare-cef.ps1` to download and verify the pinned [anomalyco Windows x64 CEF release](https://github.com/anomalyco/cef-builds/releases/tag/158.0.7%2Bg8900448%2Bchromium-158.0.8127.108). This third-party build enables H.264 and AAC.
3. Set CARGO_HOME to your populated offline Cargo cache and run:

```powershell
.\build.ps1 -Check
.\build.ps1 -Setup
.\build.ps1 -Bench -Runs smoke,saver,saver50
```

The browser runs from `.stage\VesperCEF.exe`. The installer is written to `dist\Vesper-Setup-0.6.5.exe`. See [the benchmark report](COMPARISON.md) for measured RAM results.
