# Vesper CEF experimental build

Windows x64 • English • WPF • CefSharp 158.0.70 • Chromium 158.0.8127.108

## Run

Launch **dist\VesperCEF.exe** from the project or **VesperCEF.exe** from the extracted portable package. Keep the adjacent DLLs, subprocess, resource packs and locales directory together. The application needs .NET Framework 4.8 and the Visual C++ x64 runtime. It does not use the Edge WebView2 Runtime.

The **CEF** marker in the tab bar and the **Vesper CEF** Alt+Tab title identify this build. It uses its own single-instance mutex and stores its data in `%LOCALAPPDATA%\VesperCefExperimental`. It can run alongside the stable browser. It does not import stable cookies, sessions, passwords or settings. Closing a window saves its own session, and only the selected site loads at startup.

Use Ctrl+T, Ctrl+W, Ctrl+Shift+T, Ctrl+L, Ctrl+H, Ctrl+J and Ctrl+Comma as in Vesper. The home page, English interface, themes, custom backgrounds, notes and shortcut management come from the 0.4.1 shell.

## Scope and limitations

This unsigned preview is for local experiments and non-sensitive sites. It bundles a specific Chromium build. It does not receive Edge security updates or install its own updates. Do not use it for banking, sensitive accounts or untrusted downloads.

- HTTP and HTTPS are supported. The preview rejects permission prompts, including camera and microphone access. Browser-initiated popups require a user gesture and open as independent tabs. Flows that require a window opener may fail.
- Downloads use a save dialog and a session status list. There is no download manager for resuming or canceling transfers.
- Tab icons use built-in site artwork or a fallback icon. Site color schemes and media behavior may differ from WebView2.
- CEF renders web pages through the WPF control. Idle background pages are frozen through Chromium's page lifecycle API. The preview skips pages with subframes or playing audio/video elements. This heuristic cannot detect all media or calls. Select Never under Settings → Tabs for continuous background operation.
- Changing the preload setting affects the spare web view. Once initialized, the shared CEF runtime stays loaded until exit.
- The comparison uses synthetic local HTTP pages. It does not certify external sign-in, downloads, protected video, real-world websites or long sessions.

## Build

Run PowerShell from this directory with Visual Studio Build Tools and a Roslyn C# compiler installed.

```powershell
.\build.ps1 -Stage -Check
.\build.ps1
```

The script downloads pinned x64 and managed packages from NuGet, verifies SHA-256 on the archives and compiles the copied source tree. The first command runs a smoke test from .stage. The second creates dist. The source archive excludes binary packages, build caches, personal data and logs.

Run `./tests/compare.ps1` inside this directory next to the original Vesper 0.4.1 project. The comparison compiles a test-only copy of the original source using its original XAML and WebView2 dependencies in this project's .build/reference directory. The production executable is not used for tests. Each process uses a new synthetic directory in `%LOCALAPPDATA%\VesperBench\Compare`.

See [comparison](COMPARISON.md) for measurements. The runtime package contains CEF and CefSharp license notices. This build is experimental and has not been published or installed.
