# Vesper release notes

## 0.4.1

- Vesper now uses US English for tabs, tooltips, panels, settings, search keywords, the shortcut list, dates, prompts and error messages. It also requests US English for WebView2 UI. Restored blank tabs use the new title. Site content and user data are preserved.
- When preloading is enabled, Vesper starts the blank controller as soon as the window handle is available. It prepares the browser settings and event handlers before the first request. The built-in wallpaper decodes in parallel with window setup.
- The memory manager no longer writes the low memory target a second time just before suspension. WebView2 manages its own target during suspend and resume. The Tabs panel explains the difference between sleeping and keeping tabs in low-memory mode.
- The history panel asks for confirmation in English before clearing visits and recently closed tabs.
- The performance suite can now test a synthetic profile on the same volume as the production profile, record a first navigation without a typing delay and compare sleeping tabs with a timed awake control. Measurements separate resident renderer memory from private committed bytes.

## 0.4

- Graphite, Black and Light themes cover the home page, controls, shortcuts and wallpaper shading. The former Midnight preference maps to Black.
- Tabs shrink to site icons and keep the active tab underlined. Hovering reveals the title.
- Stop cancels pending navigation during initialization. A late completion cannot replace a newer navigation. User-initiated HTTP(S) popups can retain an opener and close independently.
- The spare controller expires after 45 seconds, on minimize or when switching to an existing website. Inactive websites use a lower memory target. Denied camera or microphone permissions no longer block sleep indefinitely.
- Blank tabs keep separate search drafts. The home download panel lists recent downloads. History uses recycled rows, and the closed-tab stack can be cleared even with an empty history.
- Unsupported explicit URI schemes are rejected before search. Null profile lists are recovered independently. Automatic saves write a snapshot in the background.
- Settings search includes actual labels and commands. Selected text uses contrast-aware colors. Snow and stars scale with the window.
- GIFs share a frame buffer. Custom still images decode at up to 3840 pixels on the longer side. Restoring an active website defers decoding the wallpaper.

## 0.3.1

- Settings use a centered panel, search and animated section transitions. Windows handles minimizing and closing the browser.

## 0.3

- Introduced Graphite, Midnight and Light themes, accent colors, Mist and Eclipse scenes and custom PNG, JPEG and GIF backgrounds.
- Added individual animation switches and optional web tab preloading.

## 0.2

- Added hair motion, blinking, twinkling stars, tab transitions, shortcut hover effects and background blur.
- The Alt+Tab title stays Vesper.

## 0.1

- First portable Windows x64 release with a WPF interface, WebView2, home page, tab navigation, panels and a local profile.

The early release history was compiled from project documentation and local source archives.
