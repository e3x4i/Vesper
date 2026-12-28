# 0.4.1 Rust Fix 1

- Fixed the startup navigation filter that cancelled the embedded interface and left a blank window. Added a startup failure notice.
- Isolated the repaired executable and profile so the previous build can stay open.
- Added UI readiness, wallpaper, settings and timer checks. Added fresh-process startup trials and a 50-tab local workload.

# 0.4.1 Rust preview

- Added a separate Rust-based Windows browser with its own application lock, data folder, release output and build cache.
- Ported the Vesper layout, theme palettes, settings, shortcuts, notes, bookmark and history panels, search providers, wallpaper import and animation controls.
- Added lazy session restoration, tab actions, audio and popup handling, native downloads, full screen, zoom and keyboard commands.
- Added a background lifecycle freeze path and separate memory comparison scenarios for the previous suspension behavior.
