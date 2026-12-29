# Vesper 0.4.1

Vesper is an experimental Windows x64 browser built with C#, WPF and the Microsoft Edge WebView2 Runtime. Its interface uses US English. Web content, site titles, your notes and bookmarks keep their original language.

![Vesper home page](preview.png)

## Start Vesper

Extract the entire portable archive and open **Vesper.exe**. From a source checkout, open **dist\Vesper.exe** after building. Keep the three DLLs next to the executable. Vesper requires .NET Framework 4.8 or later and the [WebView2 Runtime for x64](https://developer.microsoft.com/microsoft-edge/webview2/). You do not need to install Vesper or make it your default browser.

The title in Alt+Tab stays **Vesper**. Closing the last tab opens a blank tab. The Home button replaces the current site with the home page. Use the plus button to keep the site open in another tab.

## Make it yours

Press **Ctrl+,** or click the gear. Search for a setting by name. **Appearance** offers Graphite, Black and Light themes, a custom #RRGGBB accent color, Mist and Eclipse wallpapers, and a file picker for PNG, JPG, JPEG and animated GIF files. Vesper copies the selected file to your local profile. The theme changes the toolbar, home page, shortcut icons, search box, buttons and wallpaper shading. Sites can follow the requested light or dark color scheme.

![Appearance settings](settings.png)

**Home** controls the clock, shortcuts and default search engine. The button on the left of the home search box also switches search engines. Right-click a shortcut to edit it. Middle-click it to open the site in a new tab. For local development, enter an address such as `localhost:3000`.

**Animations** lets you control character motion, GIF playback, snowfall, shooting stars and transitions. Pausing on the home page keeps these choices. The background stops moving while a website or a panel is open and when the window is minimized. Windows handles minimizing and closing the window.

## Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| New tab, close tab, reopen closed tab | Ctrl+T, Ctrl+W, Ctrl+Shift+T |
| Next or previous tab | Ctrl+Tab, Ctrl+Shift+Tab |
| Select a tab, select the last tab | Ctrl+1 through Ctrl+8, Ctrl+9 |
| Focus the address bar, go home | Ctrl+L, Alt+Home |
| Back, forward, reload | Alt+Left, Alt+Right, Ctrl+R |
| Reload without cache | Ctrl+Shift+R |
| Add or remove a bookmark | Ctrl+D |
| Bookmarks, history, downloads | Ctrl+Shift+O, Ctrl+H, Ctrl+J |
| Zoom in, zoom out, reset zoom | Ctrl+Plus, Ctrl+Minus, Ctrl+0 |
| Settings, full screen, dismiss | Ctrl+Comma, F11, Esc |

Tabs shrink to site icons as space runs out. Hover to read the title, middle-click to close a tab, or right-click to duplicate, mute or close other tabs. On the home page Ctrl+J shows up to 20 downloads from this session. On a site it opens the WebView2 download manager.

## Startup and memory

- Blank tabs share a native home page. Each has a separate search draft in memory.
- **Settings → Tabs → Preload a web tab** starts one blank web view while the window opens. The spare is released after 45 seconds of inactivity, on minimize or on return to a live site. Typing on the home page can start it again. Turn this off if you prefer lower idle memory.
- At startup Vesper loads only the selected website. Other restored tabs load when selected. Session restore saves URLs, titles, order and selection. Web forms and scroll positions do not survive a restart.
- Hidden pages use a lower memory target. Vesper checks every 15 seconds for tabs eligible for sleep. Choose 1, 5 or 15 minutes, or Never. The default is 5 minutes. Sleep pauses background scripts to save CPU. It can increase resident memory on lightweight sites. Choosing **Never** leaves the lower memory target in place without requesting suspension.
- Loading tabs and tabs playing audio stay awake. Vesper conservatively protects potential calls when a camera or microphone permission is granted or unresolved. A stored permission can keep a tab awake after a call ends.

## Local data and limitations

Vesper keeps its profile in `%LOCALAPPDATA%\VesperBrowser`. The file `profile.json` holds settings, notes, shortcuts, bookmarks, up to 300 history entries and the current session in plain text. WebView2 keeps site data and cache in the `WebView` subfolder. Clearing history also clears the list of up to 50 recently closed tabs. It preserves cookies, site data, open tabs and bookmarks. Settings may temporarily display a snapshot of the active site in memory.

This build is unsigned. It supports up to 80 tabs and six shortcuts. There is no private browsing, sync, extension support or automatic updater. External protocols and automatic password saving are disabled. User-initiated HTTP(S) popups can return results to their opener. Compatibility with individual sign-in services varies. Use an established browser for sensitive accounts and payments.

## Build and test

From PowerShell in the repository root, with Visual Studio or Build Tools and Roslyn installed, run

```powershell
.\build.ps1 -Stage -Check
.\build.ps1
.\tests\speed.ps1 -LocalProfile
.\tests\audit.ps1 -LocalProfile -Runs @('nowNew','nowAgain','onNew','onAgain','ram','control')
```

The build script verifies the SHA-256 of Microsoft.Web.WebView2 1.0.4258.31 from NuGet and checks cached runtime files against the archive. The first command builds and tests a staged copy. The second updates `dist`. Visual Studio users can open `Vesper.csproj`.

Tests use loopback HTTP and synthetic profiles. `-LocalProfile` uses a separate `%LOCALAPPDATA%\VesperBench` folder on the same volume as the application profile. Omit it to measure storage in the checkout. See [measurements](PERFORMANCE.md), [change history](CHANGELOG.md) and [architecture](ARCHITECTURE.md).
