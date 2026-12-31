# Vesper 0.6.4 · Native CEF

Vesper is a lightweight Windows x64 browser built with Rust and Chromium Embedded Framework (CEF). The 2.7 MiB online installer downloads Chromium 158 (verified via embedded SHA-256) with the Windows process sandbox enabled — no Microsoft Edge WebView2 dependency. The interface is in English.

**[Website (e3x4i.cc/vesper)](https://e3x4i.cc/vesper)** · **[Download Vesper 0.6.4](https://github.com/e3x4i/Vesper/releases/tag/v0.6.4)** · [All Releases](https://github.com/e3x4i/Vesper/releases) · [Changelog](CHANGELOG.md) · [Benchmarks](COMPARISON.md) · [MIT License](LICENSE)

![Vesper home page with the Mist scene](docs/images/home-063.png)

## New in 0.6.4

- Open **Settings → Appearance → Navigation layout** to try **Zen Sidebar**. Press **Ctrl+Alt+S** for compact mode. Right-click a tab to add a site to Essentials.
- Search Settings for **Toolbar icons**, **Clock position** or a specific keyboard shortcut. Edit matching controls directly. Settings now opens over a lightly blurred live page.
- Rebind keys in **Settings → Shortcuts**, import a CSV into the unlocked password vault and manage active transfers from the Downloads panel.

## Start Vesper

Run **Vesper-Setup-0.6.4.exe** (`2.68 MiB`). The native Win32 online installer downloads `Vesper-0.6.4-win64.zip` over HTTPS, verifies its SHA-256 checksum, and supports **Install**, **Update** (automatically detecting existing installations while preserving your profile), **Repair**, and **Uninstall**, with custom folder selection (**Change**). An offline/portable zip is also attached to every release.

Click **+** to open a new tab or drag tabs left/right to reorder them. Both the top address bar and start-page search show recent searches and visited sites with translucent inline autocomplete (**Tab** / **→** to complete, **↓** / **↑** to pick). Right-click a shortcut to edit it or middle-click to open it in a new tab.

![Vesper smart search suggestions and inline autocomplete](docs/images/search-063.png)

## Make it yours

Press **Ctrl+,** (or open the Vesper dropdown menu) to open the redesigned Settings.

![Redesigned Appearance settings with 4 themes, icon packs, and accent colors](docs/images/appearance-063.png)

- **4 Themes (2 Dark · 2 Light)** — Choose **Graphite**, **Obsidian**, **Cloud**, or **Alabaster**, set a custom hex accent color, and pick **Fluent**, **Minimal Line**, or **Soft Bold** toolbar icons.
- **4 Animated Start-Page Scenes** — Switch between **Mist** (dark), **Ember** (dark, glowing embers & snow), **Paper** (light, floating petals), and **Veil** (light, drifting mist & birds), or import your own PNG, JPG, JPEG, GIF, or WebP.
- **Movable Start Page Layout** — Independently align both the **Search bar** and **Clock** to **Left**, **Center**, or **Right** in **Settings → Home**.

| Ember · Obsidian Dark | Paper · Cloud Light | Veil · Alabaster Light |
| :---: | :---: | :---: |
| ![Ember](docs/images/ember-063.png) | ![Paper](docs/images/paper-063.png) | ![Veil](docs/images/veil-063.png) |

## Password Manager & Privacy

- **Password Manager (Windows Hello + DPAPI)** — Open **Settings → Passwords** (or **Menu → Passwords**). Credentials are stored locally in `vault.dpapi`, encrypted with Windows DPAPI, and unlocked via native WinRT **Windows Hello** (PIN, fingerprint, or face). Includes automatic **Save / Update password** dropdown prompt on login forms, one-click **Autofill**, search, add/edit/delete, an 18-character password generator, and automatic lock when Settings closes.
- **Everyday Browser Essentials** — **Default browser** registration + external link handoff (Telegram/Discord links open in a new tab), **Right-click context menu** (open link/image in new tab or Incognito, copy/save image, search selected text), **Tab audio indicator** with 1-click Mute/Unmute, **1-click in-browser updater**, optional **Bookmarks bar** (`Ctrl+Shift+B`), **Search open tabs** (`Ctrl+Shift+A`), middle-click tab close, **Find in page** (`Ctrl+F`), **Incognito window** (`Ctrl+Shift+N`), **Drag & Drop tab reordering**, **Chrome / Edge bookmark importer**, **Clear browsing data** (history, cookies, cache), and enhanced **Downloads** (`Open` / `Show in folder`).
- **Privacy & Security** — Windows DPAPI profile encryption, Windows Hello browser lock, HTTPS-Only mode, BiDi URL spoofing protection, built-in AdBlock & Tracker blocking (`Basic / Balanced / Strict` + DNT / Sec-GPC), risky executable download guard, and per-session site permission controls.

![Vesper Password Manager protected by Windows Hello](docs/images/passwords-063.png)

## Keep tabs ready

Right-click a tab to pin it. Pinned tabs stay compact on the left and are protected from automatic unloading. For sites you always want running, add the domain under **Settings → Tabs & Memory → Always keep these sites active**. Subdomains are included.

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
2. Place the matching Windows x64 CEF runtime and resources in `.build\cef-runtime`. The files listed in `$nativeFiles` in [build.ps1](build.ps1), including `CEF-LICENSE.txt`, go directly in that folder. Include `locales\en-US.pak`.
3. Place the CEF sandbox launcher in `.build\cef_bootstrap\bootstrap.exe`. Set `VESPER_CEF_RUNTIME` to the absolute path of `.build\cef-runtime` and `CARGO_HOME` to your populated offline Cargo cache. Run PowerShell from the repository root:

```powershell
.\build.ps1 -Check
.\build.ps1 -Setup
.\build.ps1 -Bench -Runs smoke,saver,saver50
```

The browser runs from `.stage\VesperCEF.exe`. The installer is written to `dist\Vesper-Setup-0.6.4.exe`. See [the benchmark report](COMPARISON.md) for measured RAM results.
