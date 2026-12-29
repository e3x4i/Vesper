# Vesper 0.4.4

An experimental browser for Windows x64. Vesper uses Rust for window management, tabs and local storage, and Microsoft Edge WebView2 to render websites. The interface is in English.

**[Download Vesper for Windows](https://github.com/e3x4i/Vesper/releases/download/v0.4.4/Vesper-Setup-0.4.4.exe)** · [Release notes](CHANGELOG.md) · [Known issues](BUGS.md)

![Vesper 0.4.4 showing the Mist wallpaper, search and shortcuts](docs/images/home.png)

## Start Vesper

Run **Vesper-Setup-0.4.4.exe**. If Windows is missing the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/), install the x64 Evergreen Runtime first. This release also finds your Desktop when OneDrive manages it.

Click **+** to open a new tab. The home search box lets you switch between Google, DuckDuckGo and Bing. Right-click a shortcut to edit it or middle-click to open it in another tab.

## Make it yours

Press **Ctrl+,** to open Settings. Use the search field to find a setting or start with **Appearance**.

![Appearance settings with theme previews, toolbar icons and accent colors](docs/images/appearance.png)

- **Appearance** — Choose Graphite, Black or Light, set a custom accent, and pick Fluent, Minimal Line or Soft Bold toolbar icons.
- **Wallpaper** — Switch between Mist and Eclipse or import a PNG, JPG, JPEG or animated GIF.
- **Home and Animations** — Choose what appears on the new tab page and adjust motion and transitions.

## Keep tabs ready

Right-click a tab to pin it. Pinned tabs stay compact on the left and are protected from automatic unloading. For sites you always want running, add the domain under **Settings → Tabs → Always keep these sites active**. Subdomains are included.

**Memory Saver** can pause background scripts or unload inactive pages. An unloaded tab stays in the tab strip with a dashed ring around its icon. Select it to reload the page. Vesper then tries to restore your scroll position.

| Mode | Normal inactivity limit | At 85% system memory use or higher |
| --- | --- | --- |
| Off | No automatic pause or unload | Same |
| Freeze | Pause after 1, 5 or 15 minutes, or never | Same |
| Moderate | Unload after 60 minutes | 15 minutes |
| **Balanced (default)** | **Unload after 30 minutes** | **5 minutes** |
| Maximum | Unload after 10 minutes | 1 minute |

Vesper checks for activity such as audio playback, camera or microphone use, downloads and unsent form input before unloading a page. Save important work before leaving a tab unattended.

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

Vesper 0.4.4 keeps the existing `%LOCALAPPDATA%\VesperRust042` folder so upgrades retain tabs, bookmarks, notes and preferences. Windows DPAPI protects saved profile data by default. WebView2 stores website data separately in the `WebView` subfolder.

## Build from source

Use Windows x64 with Rust (MSVC), Visual Studio C++ Build Tools and the Windows SDK. From the repository root, run PowerShell:

```powershell
.\build.ps1
```

Run `dist\VesperRust.exe` directly or use `dist\Vesper-Setup-0.4.4.exe`. For a portable copy, keep the images folder beside the executable.

### Checks and memory tests

```powershell
.\build.ps1 -Stage -Check
.\tests\memory.ps1 -Runs saver,saver50
```

See [performance measurements](PERFORMANCE.md) for the test setup and results.
