# Vesper 0.4.1 architecture

Vesper.exe is a Windows x64 WPF shell targeting .NET Framework 4.8. The installed Microsoft Edge WebView2 Runtime renders websites. The build pins the SDK version and verifies the package hash and unpacked dependencies. The partial class `Vesper.Browser` shares state across the source files.

| Action | Implementation | Invariants |
| --- | --- | --- |
| Start | App.cs → Lifecycle.cs → CreateAsync | One profile and environment. On the home page, a spare controller starts at SourceInitialized when preloading is enabled. |
| Enter a URL | App.cs → Submit → Profile.Resolve → Tabs.cs | Support HTTP(S), Unicode text, localhost and ports. Reject explicit unsupported schemes. |
| Open a tab | Tabs.cs → Lifecycle.cs → WebView2 | A shared native home page, at most one spare controller, settings applied before browsing. |
| Switch tabs | Tabs.cs → Select → SleepTabs → TrySuspendAsync | Preserve forms, account for audio and media requests, check identity after awaits, resume on selection. |
| Open a popup | Tabs.cs → Popups.cs → Wire → NewWindow | Require a user action and HTTP(S). Preserve opener when allowed. A page can close its own tab without closing Vesper. |
| Save | Settings.cs / Panels.cs → Changed → SaveInBackground → Profile.Save | Copy mutable collections. Serialize writes. Wait for any pending worker before the final save on exit. |
| Change wallpaper | Wallpaper.cs → Motion.cs → Angel.cs / Portrait.cs | Keep cropping and motion aligned, pause GIFs when hidden and dispose old frames. |
| Restore | App.cs → Profile.cs → Tabs.cs | Select the saved page and defer all other web views. Defer the full wallpaper on a restored website. |

## Data boundaries

- The production directory is `%LOCALAPPDATA%\VesperBrowser`. The profile stores URLs, history, shortcuts, notes, bookmarks and preferences in plain text. Saves use a temporary file and replacement. History is capped at 300 visits. The 50-entry reopen stack is session-only.
- Restart restores addresses, titles, selection and order. Values in forms and scroll positions are preserved only while a live page remains available.
- Profile.Web allows HTTP(S) hosts without embedded credentials. Lifecycle.cs disables web messaging, host objects, automatic password saving and external schemes before navigation. It requests US English for browser-owned content. Sites and Windows control their own localization.
- Settings use temporary in-memory snapshots of active website content. Tests must use synthetic data.

## Build and verification

Run PowerShell from the project root. `./build.ps1 -Stage -Check` builds and tests in .stage and writes .build/checks.txt. `./build.ps1` targets dist. The script compiles src/*.cs, while Vesper.csproj lists files explicitly. Shell.xaml is an embedded resource and its element names are used by C#.

See [design](DESIGN.md), [measurements](PERFORMANCE.md) and [known issues](BUGS.md).
