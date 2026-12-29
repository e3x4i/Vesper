# Vesper 0.5.0 (Native CEF 158.0.7 + Full HTML UI) — Benchmark Results

Measured with `.\build.ps1 -Bench -Runs smoke,saver,saver50` via `Observer.exe` on a synthetic profile and local loopback HTTP server. Zero .NET / CefSharp / WebView2 / Edge dependencies.

## Full Comparison (all 4 architectures)

| Metric | C# + CefSharp | C# + WebView2 (0.4.1) | Rust + WebView2 (0.4.2) | **Vesper 0.5.0 (Rust + Native CEF + Full UI)** |
| --- | ---: | ---: | ---: | ---: |
| Edge dependency | No | Yes | Yes | **No** |
| Window + UI render (warm) | 619 ms | 435 ms | 340–364 ms | **402–423 ms** |
| Startup to first page | 712 ms | 658 ms | 367–391 ms | **474–499 ms** |
| 1 tab (Resident / Private) | 184.3 MiB | 127.4 MiB | 90.8 / 230.4 MiB | **83.1 / 139.7 MiB** |
| 10 tabs (Resident / Private) | 437.0 MiB | 167.6 MiB | 157.4 / 643.0 MiB | **199.4 / 326.4 MiB** |
| 20 tabs (Resident / Private) | 699.3 MiB | 208.8 MiB | 203.5 / 919.0 MiB | **328.1 / 535.8 MiB** |
| 20 tabs + Memory Saver (+5 s) | — | — | 153.8 / 334.5 MiB | **133.0 / 194.9 MiB** |
| 50 tabs (Resident / Private) | 1484.8 MiB | 363.2 MiB | 385.5 / 1835.9 MiB | **698.6 / 1145.1 MiB** |
| 50 tabs + Memory Saver (+5 s) | 1490.6 MiB (sleep) | 530.2 MiB (sleep) | 202.9 / 387.1 MiB | **184.1 / 241.3 MiB** |
| Reload discarded tab | — | — | 65 ms | **39–40 ms** |

## Installer test (`Vesper-Setup-0.5.0.exe`)
- Standalone single-file SFX installer: **178.2 MiB** (Zero Edge / Zero WebView2, native Win32 + GDI+).
- `--test-install`: **exit=0**, full Chromium + Vesper extraction in **2.4 s**, all required files verified.
- `--test-uninstall`: **exit=0**, clean removal verified.

The table uses the 50-tab run for the open-tab checkpoints. The separate 20-tab run measured 332.0 MiB resident immediately before unloading and 133.0 MiB five seconds later. The 20-tab checkpoint in the 50-tab run was 328.1 MiB. The observer forces inactivity to test unloading without waiting for the normal timeout.
