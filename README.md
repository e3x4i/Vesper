# Vesper Rust Experimental

This is a minimal Windows x64 browser built with Rust, Win32 and the installed Microsoft Edge WebView2 Runtime. The original WPF builds remain independent. Launch **dist/VesperRust.exe** or extract the full portable ZIP and open **VesperRust.exe**. The home wallpaper lives next to the executable. The loader is linked into the executable.

The app has its own instance lock and a persistent WebView2 profile under `%LOCALAPPDATA%\VesperRustExperimental`. Cookies and website storage can persist after exit. No stable profile is imported. Tab titles and recently closed URLs live in memory for this session only.

## Controls

- Type a web address or a Google query in the top bar or the home search box. Press Enter to submit. Fully qualified HTTP and HTTPS URLs are supported. Bare domain names default to HTTPS.
- Use Ctrl+T, Ctrl+W and Ctrl+Shift+T to create, close and reopen tabs. Middle-click closes a tab even after labels collapse. Closing the last tab exits.
- Ctrl+Tab and Ctrl+Shift+Tab cycle through tabs. Ctrl+1 to Ctrl+8 select by position. Ctrl+9 jumps to the last tab. Use the keyboard to reach tabs beyond the visible strip.
- Ctrl+L selects the address. F5 or Ctrl+R reloads. Alt+Left and Alt+Right move through history. Alt+Home resets the current tab to the start page.
- The moon switch controls automatic sleep for this session. After five minutes in the background, an idle tab becomes eligible. Loading and audible tabs are skipped. A sleeping tab shows a small z. Switching to it resumes the same document. Turning sleep off resumes all tabs. Disable sleep for calls or background work that must keep running.

## Scope

The home page and toolbar use Win32 controls, GDI and GDI+ with a static Vesper wallpaper. A blank controller is prepared for the current new tab, then released after about 45 seconds of inactivity. Each navigated tab has its own WebView2 controller in a shared environment.

This unsigned prototype omits the WPF settings, themes, animation system, session restore, history manager, bookmarks and download manager. Downloads, permission prompts, external protocols, password saving and autofill are disabled in the preview. User-initiated HTTP(S) popups open in independent tabs. Sign-in flows requiring an opener may fail. Use non-sensitive sites for experiments.

## Build and test

Use stable Rust for x86_64-pc-windows-msvc with the MSVC C++ build tools and Windows SDK. The local workspace also supports a project-only toolchain under .build. The source archive contains Cargo.lock and excludes the compiler, dependency cache, test profiles and reference binaries.

Run in PowerShell from the Rust project directory.

```powershell
.\build.ps1
.\build.ps1 -Stage -Check
.\tests\compare.ps1
```

The last two commands also need Visual Studio's Roslyn C# compiler and .NET Framework 4.8. The full three-way comparison expects the original Vesper 0.4.1 directory one level up and Vesper-CEF next to this folder, each with its source, assets and dist directory. It compiles test-only copies under this project's .build directory. All tests use fresh synthetic profiles under %LOCALAPPDATA%\VesperBench. The local test server and process counters run in a separate observer.

See [COMPARISON.md](COMPARISON.md) for the measured results.
