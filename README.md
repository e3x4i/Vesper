# Vesper 0.5.0 · Native CEF

Vesper is a lightweight Windows x64 browser built with Rust and Chromium Embedded Framework (CEF). The installer includes Chromium 158 with the Chromium process sandbox enabled. The interface is in English.

**[Download Vesper 0.5.0](https://github.com/e3x4i/Vesper/releases/tag/v0.5.0)** · [Previous 0.4.4 (WebView2)](https://github.com/e3x4i/Vesper/releases/tag/v0.4.4) · [Changelog](CHANGELOG.md) · [Benchmarks](COMPARISON.md) · [MIT License](LICENSE)

![Vesper home page with the Mist wallpaper](docs/images/home.png)

## Start Vesper

Run **Vesper-Setup-0.5.0.exe**. The installer includes the browser engine, so you can run Vesper without Edge WebView2. It installs alongside 0.4.4 and starts with a separate profile.

Click **+** to open a new tab. The home search box lets you switch between Google, DuckDuckGo and Bing. Right-click a shortcut to edit it or middle-click to open it in another tab.

## Make it yours

Press **Ctrl+,** to open Settings. Use the search field to find a setting or start with **Appearance**.

![Appearance settings in 0.4.4 with theme previews, toolbar icons and accent colors](docs/images/appearance.png)

- **Appearance** — Choose Graphite, Black or Light, set a custom accent, and pick Fluent, Minimal Line or Soft Bold toolbar icons.
- **Wallpaper** — Switch between Mist and Eclipse or import a PNG, JPG, JPEG or animated GIF.
- **Home and Animations** — Choose what appears on the new tab page and adjust motion and transitions.

## Keep tabs ready

Right-click a tab to pin it. Pinned tabs stay compact on the left and are protected from automatic unloading. For sites you always want running, add the domain under **Settings → Tabs → Always keep these sites active**. Subdomains are included.

**Memory Saver** can unload inactive pages. An unloaded tab stays in the tab strip with a dashed ring around its icon. Select it to reload the page. Vesper then tries to restore your scroll position.

| Mode | Normal inactivity limit | At 85% system memory use or higher |
| --- | --- | --- |
| Off | No automatic pause or unload | Same |
| Freeze | Not implemented in the CEF preview | Same |
| Moderate | Unload after 60 minutes | 15 minutes |
| **Balanced (default)** | **Unload after 30 minutes** | **5 minutes** |
| Maximum | Unload after 10 minutes | 1 minute |

Vesper runs a fail-closed DOM probe (`eligible.js`) before unloading a background tab to protect unsent form input, `contentEditable` fields, active audio/video, `beforeunload` handlers and inaccessible iframes. When you return to an unloaded tab, Vesper reloads it and restores the scroll position.

## Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| New tab / close tab / reopen last closed tab | Ctrl+T / Ctrl+W / Ctrl+Shift+T |
| Next / previous tab | Ctrl+Tab / Ctrl+Shift+Tab |
| Focus the address bar | Ctrl+L |
| Reload / reload without cache | Ctrl+R / Ctrl+Shift+R |
| Bookmark page / open bookmarks | Ctrl+D / Ctrl+Shift+O |
| History / downloads | Ctrl+H / Ctrl+J |
| Zoom in / out / reset | Ctrl+Plus / Ctrl+Minus / Ctrl+0 |
| Open settings | Ctrl+, |

## Local data

The preview stores its profile in `%LOCALAPPDATA%\VesperCef050` and Chromium data in the `CefCache` subfolder. The previous WebView2 profile stays in `%LOCALAPPDATA%\VesperRust042`. There is no automatic migration.

## Build from source

Use Windows x64, Rust stable (MSVC), Visual Studio C++ Build Tools with the Windows SDK, and Node.js. The test observer also requires Roslyn.

1. Extract the [cef.sdk 158.0.7 NuGet package](https://www.nuget.org/packages/cef.sdk/158.0.7) into `.build\cef_sdk`. Check for `CEF\include` and `CEF\x64\release\libcef.lib` inside it.
2. Place the matching Windows x64 CEF runtime and resources in `.build\cef-runtime`. The files listed in `$nativeFiles` in [build.ps1](build.ps1), including `CEF-LICENSE.txt`, go directly in that folder. Include `locales\en-US.pak`.
3. Run PowerShell from the repository root.

```powershell
.\build.ps1 -Check
.\build.ps1 -Setup
.\build.ps1 -Bench -Runs smoke,saver,saver50
```

The browser runs from `.stage\VesperCEF.exe`. The installer is written to `dist\Vesper-Setup-0.5.0.exe`. See [the benchmark report](COMPARISON.md) for the test conditions.
