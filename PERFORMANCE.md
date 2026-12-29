# Vesper Rust 0.4.2 — Performance

Measured with `.\tests\memory.ps1 -Runs saver,saver50` on a synthetic profile and local loopback HTTP server (`Observer.exe` + `MeasureRust.exe`, mode `Balanced`).

## Memory Saver benchmark

| Scenario | State | Processes | Resident RAM | Private Commit | Notes |
| --- | --- | ---: | ---: | ---: | --- |
| `saver` (20 tabs) | 1 tab | 8 | 92.7 MiB | 231.5 MiB | startup render 364 ms, first load 26 ms |
| `saver` (20 tabs) | 10 tabs | 17 | 160.2 MiB | 658.9 MiB | |
| `saver` (20 tabs) | 20 tabs | 27 | 206.1 MiB | 918.2 MiB | |
| `saver` (20 tabs) | 17 discarded (+5 s) | 10 | 153.8 MiB | 334.5 MiB | 3 kept (active, pinned, form); reload 74 ms |
| `saver50` (50 tabs) | 1 tab | 8 | 90.8 MiB | 230.4 MiB | startup render 340 ms, first load 26 ms |
| `saver50` (50 tabs) | 20 tabs | 27 | 203.5 MiB | 919.0 MiB | |
| `saver50` (50 tabs) | 50 tabs | 57 | 385.5 MiB | 1835.9 MiB | |
| `saver50` (50 tabs) | 47 discarded (+5 s) | 10 | 202.9 MiB | 387.1 MiB | 3 kept (active, pinned, form); reload 65 ms |
| `saver50` (50 tabs) | back to 1 tab | 8 | 184.3 MiB | 377.2 MiB | |

## Comparison with 0.4.1 Fix 1

- In 0.4.1 Fix 1, sleeping/freezing 49 of 50 tabs increased resident RAM from 378 MiB to 532 MiB.
- In 0.4.2, discarding 47 of 50 tabs drops process count from 57 to 10, resident RAM from 385.5 MiB to **202.9 MiB** (−47%), and private commit from 1835.9 MiB to **387.1 MiB** (−79%), while preserving pinned tabs and unsent form values.
