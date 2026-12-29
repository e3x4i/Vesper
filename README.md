# Vesper Rust 0.4.1 Fix 1

Windows x64 • Microsoft Edge WebView2 Runtime • English

Use **dist-fix1/VesperRust.exe** from this project. The original dist directory still contains the previous preview. Alternatively, extract the Fix 1 portable ZIP and launch **VesperRust.exe**. Keep the images folder beside it. This preview has a separate application lock and profile in `%LOCALAPPDATA%\VesperRust041Fix1`. It never imports an existing browser profile. URLs, bookmarks, notes, shortcuts and preferences are stored in plain text in profile.json. Website data is in WebView. Closing the app retains the selected tab, tab order and titles if session restore is enabled. Form values are only preserved while the tab stays live.

The executable contains the Rust application and the compiled-in HTML, CSS and JavaScript presentation. The UI has a dedicated WebView2 controller. The controller serves the embedded HTML directly from memory at a fixed internal URL and accepts messages only after it serves that document. Its native command bridge is confined to the in-memory document. The page controllers disable host objects, web messages, password saving and autofill. User-initiated HTTP(S) popups can open a new tab with WebView2's opener relationship. Camera and microphone decisions are not saved by this preview. Media requests conservatively keep a tab awake until the document changes. Use a non-sensitive profile while evaluating this unsigned preview.

## Quick reference

- Ctrl+T, Ctrl+W and Ctrl+Shift+T manage tabs. Middle-click closes a tab. Right-click opens duplicate, mute and close actions. Use Ctrl+Tab, Ctrl+Shift+Tab and Ctrl+1 through Ctrl+9 to switch. Up to 80 tabs can be open.
- Ctrl+L focuses the address, Alt+Home returns to the start page, F11 toggles full screen. Ctrl+Shift+R reloads without cache.
- Ctrl+D bookmarks the page. Ctrl+Shift+O shows bookmarks. Ctrl+H shows history. Ctrl+J uses the native download manager on a site and shows recent transfers on the home page.
- Ctrl+Comma opens settings. Pick Graphite, Black or Light, enter a hex accent, or choose a local PNG, JPEG or GIF. Import copies an image of up to 64 MiB into the preview profile. Right-click a shortcut to edit it.
- Background tabs request WebView2's low-memory target as soon as eligible. Settings → Tabs offers 1, 5 or 15 minutes and Never. This preview uses Chromium page lifecycle freezing as a trial alternative to WebView2 suspension. Select Never if continuous background work is important.

## Rebuild

Run PowerShell in the project root. The project uses the stable x86_64-pc-windows-msvc Rust toolchain, the Windows SDK and MSVC C++ build tools. The build script can also read the toolchain beside this project in Vesper-Rust. The project has its own Cargo cache and target directory.

```powershell
.\build.ps1
.\build.ps1 -Stage -Check -StaticOnly
```

The first command builds dist-fix1. The second requires Node.js and compiles the two targets, checks JavaScript syntax and runs offline unit tests. The StaticOnly switch skips launching WebView2. Omitting it runs a separate smoke scenario with a temporary profile and a loopback HTTP server. The optional observer requires Visual Studio's Roslyn compiler and .NET Framework 4.8.

See [performance notes](PERFORMANCE.md) for test results and [known limitations](BUGS.md) before using the preview.
