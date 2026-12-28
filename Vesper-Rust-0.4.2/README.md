# Vesper Rust 0.4.2

Windows x64 • Microsoft Edge WebView2 Runtime • English

Use **.stage/VesperRust.exe** (or run `.\build.ps1` to produce `dist/VesperRust.exe` and the standalone installer `dist/Vesper-Setup-0.4.2.exe`). Keep the `images` folder beside the executable if running portable. This build uses a separate application lock and profile in `%LOCALAPPDATA%\VesperRust042`. It never imports an existing browser profile. URLs, bookmarks, notes, shortcuts, pinned state and preferences are stored in plain text in `profile.json`. Website data is stored in `WebView`.

## Memory Saver (new in 0.4.2)

- **Settings → Tabs → Memory saver** offers five modes:
  - **Off** — keeps background tabs live (only WebView2's low-memory hint is used).
  - **Freeze** — pauses background scripts after 1, 5 or 15 minutes (or Never) without closing the controller.
  - **Moderate** — discards inactive background tabs after 60 min (15 min at ≥85% system memory load).
  - **Balanced** (default) — discards inactive background tabs after 30 min (5 min at ≥85% memory load).
  - **Maximum** — discards inactive background tabs after 10 min (1 min at ≥85% memory load).
- **Tab protection**: active tab, pinned tabs, sites in **Always keep these sites active** (including subdomains), tabs with audio, camera, microphone, screen sharing, notifications, active downloads, popups/openers, submitted non-GET pages, or unsent form input (`ui/eligible.js`, fail-closed) are never discarded.
- **Pin tabs**: right-click a tab to pin or unpin it. Pinned tabs stay compact on the left and are persisted across restarts.
- **Visual indicator**: discarded tabs show a dashed ring around their icon (can be toggled in Settings → Tabs) and reload automatically with scroll restoration when selected.

## Rebuild & checks

Run PowerShell in `Vesper-Rust-0.4.2`:

```powershell
.\build.ps1 -Stage -Check
.\tests\memory.ps1 -Runs saver,saver50
```

See [PERFORMANCE.md](PERFORMANCE.md), [CHANGELOG.md](CHANGELOG.md) and [BUGS.md](BUGS.md) for details.
