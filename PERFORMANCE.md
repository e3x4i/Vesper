# Vesper performance

## 0.4.1 — December 28, 2026

All runs used this Windows 11 x64 PC (10.0.26300), Balanced power mode, WebView2 Runtime 159.0.4402.78, CHECK builds, loopback HTTP and synthetic profiles. The checkout and default test directory are on E, a USB drive. Vesper normally keeps its profile under Local AppData on C, an NVMe drive. Local runs used separate test folders on C. No personal browser data was used.

### First navigation

The previous six-second figure came from creating a fresh profile on E. Most of the time elapsed before the loopback server even saw the request. On C, the old 0.4 build already took only 42–46 ms after the simulated typing delay. The difference between drives cannot be credited to a software change. The test establishes a strong storage-location effect without isolating individual I/O operations.

Vesper 0.4.1 starts the preloaded controller at window handle creation, configures it before the first request and overlaps decoding of the built-in wallpaper with XAML loading. The following paired tests use the same local page and NVMe volume. Each pair starts a new process with an empty directory and then starts another process with that same directory. The initial 0.4 diagnostic profiles were under Local AppData/Temp. The new test harness uses Local AppData/VesperBench.

| Time from Submit to a completed, titled page on C | 0.4 readings, ms | Median | 0.4.1 readings, ms | Median |
| --- | --- | ---: | --- | ---: |
| Immediate after first render, new | 723, 465, 705 | 705 | 269, 333, 397 | 333 |
| Immediate after first render, reused | 421, 507, 584 | 507 | 227, 248, 284 | 248 |
| 1650 ms warm-up, new | 46, 42, 44 | 44 | 46, 172, 131 | 131 |
| 1650 ms warm-up, reused | 45, 45, 42 | 45 | 554, 213, 60 | 213 |

Immediate navigation improved by 53% for fresh profiles and 51% for reused profiles in this small sample. Including initial window setup, the median elapsed time from the diagnostic process timer to the first local page on a new profile went from 1314 to 949 ms. The warm-up series was slower and variable. The first frame in the separate 96-check suite was 1072 ms and the host working set was 117 MiB, versus 727 ms and 114 MiB in the 0.4 suite. These are single observations under varying load. They do not predict when a complex remote website will become interactive.

### Standard speed suite

Three new profiles per volume. Four HTML navigations per process. Each entry is the time in milliseconds from Submit to the loading flag clearing, excluding a 1650 ms wait before each Submit. This differs from the title-checking audit above.

| Version and profile volume | Run | First | Second | Third | Fourth |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0.4.1 C | 1 | 62 | 32 | 32 | 44 |
| 0.4.1 C | 2 | 58 | 24 | 43 | 31 |
| 0.4.1 C | 3 | 63 | 38 | 29 | 31 |
| 0.4.1 E | 1 | 5952 | 48 | 33 | 32 |
| 0.4.1 E | 2 | 6312 | 35 | 34 | 47 |
| 0.4.1 E | 3 | 6618 | 42 | 26 | 42 |
| 0.4 E | 1 | 6571 | 26 | 26 | 40 |
| 0.4 E | 2 | 6325 | 24 | 24 | 29 |
| 0.4 E | 3 | 5557 | 28 | 26 | 27 |
| 0.3.1 E | 1 | 6749 | 41 | 45 | 45 |
| 0.3.1 E | 2 | 6108 | 59 | 50 | 41 |
| 0.3.1 E | 3 | 6643 | 42 | 46 | 49 |

All six 0.4.1 runs succeeded. On C the median was 62 ms for the first navigation and 32 ms for the next nine. On E the respective medians were 6312 and 35 ms. The fresh USB profile delay remains essentially unchanged.

### Memory investigation

The test loads 20 small pages with input fields and ages the timestamps of 19 background tabs by six minutes. In the sleep run the browser requests suspension and waits for 19 confirmations. The control skips suspension. Periodic maintenance is disabled in both diagnostic runs. Counts come from Windows Process counters matched by PID to Vesper and the associated WebView2 environment. There were no missing PIDs. Renderer counters are a subset of the total, not an extra allocation.

| 0.4.1 sample on C | Asleep | Host private WS | WebView2 private WS | Total private WS | Renderer private WS | Renderer private bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Before sleep | 0 | 61.4 | 133.6 | 195.0 | 45.5 | 385.6 |
| Sleep +3.2 s | 19 | 60.0 | 212.6 | 272.6 | 125.4 | 382.9 |
| Sleep +10.7 s | 19 | 60.4 | 211.8 | 272.2 | 124.6 | 381.7 |
| Control start | 0 | 60.4 | 130.1 | 190.5 | 43.6 | 383.6 |
| Control +3.2 s | 0 | 59.4 | 136.2 | 195.7 | 48.4 | 383.1 |
| Control +10.7 s | 0 | 59.9 | 144.2 | 204.1 | 56.3 | 370.9 |

All memory values are MiB. Private working set (WS) is private memory currently resident in RAM. Private bytes measure private committed memory, including nonresident pages. The latter does not rise with the working set. Neither metric includes all GPU memory.

With 24 WebView2 processes throughout, renderer private WS rose 79.9 MiB during suspension while renderer private bytes fell 2.7 MiB. In the awake control, renderer private WS rose only 4.8 MiB over the same interval. This is consistent with the runtime touching pages that the earlier low-memory hint had made nonresident. It is not evidence of another 80 MiB of new allocations. A longer trace would be needed to identify the internal code paths and rule out long-term leaks.

In the 0.4 diagnostic run, direct TrySuspendAsync calls without the Vesper permission and icon code reproduced the increase (renderer WS 46.2 to 129.7 MiB). Resetting the target to Normal first did not prevent it (44.1 to 125.6 MiB). A preliminary control was contaminated by automatic maintenance after the early sample. The reported control disables that timer. The SDK documentation for MemoryUsageTargetLevel explains that suspension manages the target and ignores changes while suspended.

0.4.1 removes redundant target writes and keeps the native sleep command. Sleep saves script activity. It does not guarantee a lower resident working set on pages that were already running with a low target. Choosing Never keeps that low target without suspending. This release does not discard forms or force the operating system to trim memory.

The 0.4.1 run measured 114.0 MiB on the preloaded home page, 120.1 with one page, 159.5 with ten, 146.3 after closing 19, 174.3 with ten again, and 148.2 after returning to one. Returning home with a fresh spare used 154.2 MiB and discarding it left 68.6 MiB. Resume to a script response took 56 ms. History layout and filtering with 300 records took 36 and 102 ms in the verification run.

### Reproduce

Run these commands in order from the project root. Wait for one command to finish before running the next.

```powershell
.\build.ps1 -Stage -Check
.\tests\audit.ps1 -LocalProfile -Runs @('nowNew','nowAgain','nowNew2','nowAgain2','nowNew3','nowAgain3','onNew','onAgain','onNew2','onAgain2','onNew3','onAgain3','ram','control')
.\tests\speed.ps1 -LocalProfile
.\tests\speed.ps1
```

Local log names are .build/checks.txt, .build/speed-local.txt, .build/speed.txt and .build/audit-dc740a7c20064a10bac22cc67cb91b83.txt. Fresh audit runs generate their own identifier. These logs and synthetic profiles are excluded from releases.

## Previous results

0.4 passed 92 checks. The first-page median on E was 6325 ms (5557–6571) and the next nine had a median of 26 ms (24–40). The previous speed log boundary was 386 bytes. The original 0.3.1 suite passed 32 checks. Its median was 6643 ms (6108–6749) and subsequent median 45 ms (41–59). The first frame took 652 ms and host WS was 113 MiB. The preceding log boundary was 317 bytes. Both versions completed all three standard runs.

| Paired audit on E | 0.3.1 readings, ms | Median | 0.4 readings, ms | Median |
| --- | --- | ---: | --- | ---: |
| New with preload | 6119, 5812, 5942 | 5942 | 6908, 6153, 6471 | 6471 |
| New without preload | 8015, 7995, 7688 | 7995 | 8463, 7498, 8532 | 8463 |
| Reused with preload | 78, 58, 102 | 78 | 132, 45, 135 | 132 |
| Reused without preload | 593, 566, 1485 | 593 | 589, 732, 634 | 634 |

For the second and third 0.3.1 pairs the published time excludes an intermediate synchronous log write. The local server received new-profile requests after 5780–5921 ms with preload and 7660–7972 ms without. Only 21–32 ms elapsed from the request to completion. The 0.4 audit records the end before logging.

### Previous memory samples on E in MiB

The sum of ordinary working sets can count shared pages multiple times. All associated PIDs were located. Crash reporting processes were excluded.

| State | 0.3.1 private | 0.4 private | 0.4 host private | 0.4 web private | 0.4 host WS | 0.4 web WS | Web processes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Home without preload | 59.7 | 53.0 | 53.0 | 0.0 | 122.9 | 0.0 | 0 |
| Preloaded home | 118.0 | 120.5 | 60.6 | 59.9 | 134.9 | 271.3 | 5 |
| One page | 123.0 | 124.9 | 57.9 | 67.0 | 133.4 | 297.8 | 5 |
| Ten pages | 232.1 | 161.4 | 61.0 | 100.4 | 136.9 | 359.8 | 14 |
| Twenty pages | 360.4 | 197.0 | 61.8 | 135.2 | 137.8 | 420.9 | 24 |
| 19 sleeping | 270.6 | 275.0 | 60.2 | 214.8 | 136.3 | 622.0 | 24 |
| One after 20 | 149.9 | 146.3 | 60.4 | 85.9 | 136.7 | 295.7 | 5 |
| Ten again | 247.3 | 168.9 | 61.3 | 107.6 | 137.6 | 368.2 | 14 |
| One after 10 | 149.4 | 144.1 | 63.4 | 80.7 | 139.6 | 282.7 | 5 |
| Home with new spare | 119.0 | 150.9 | 65.1 | 85.9 | 141.4 | 316.9 | 5 |
| Spare released | 60.6 | 64.8 | 64.8 | 0.0 | 141.2 | 0.0 | 0 |

| State in 0.3.1 | Web processes | Host private | Web private | Total private | Host WS | Web WS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Home without preload | 0 | 59.7 | 0 | 59.7 | 131.7 | 0 |
| Preloaded home | 5 | 61.2 | 56.8 | 118.0 | 137.6 | 265.4 |
| One page | 5 | 59.2 | 63.9 | 123.0 | 136.6 | 291.3 |
| Ten pages | 14 | 61.8 | 170.3 | 232.1 | 139.7 | 766.5 |
| Twenty pages | 24 | 62.5 | 297.8 | 360.4 | 140.6 | 1301.7 |
| 19 sleeping | 24 | 62.4 | 208.2 | 270.6 | 140.5 | 587.8 |
| One after 20 | 5 | 63.1 | 86.8 | 149.9 | 141.4 | 294.9 |
| Ten again | 14 | 64.0 | 183.3 | 247.3 | 142.3 | 758.4 |
| One after 10 | 5 | 64.6 | 84.8 | 149.4 | 142.9 | 293.4 |
| Home with new spare | 5 | 63.9 | 55.1 | 119.0 | 142.3 | 255.2 |
| Spare released | 0 | 60.6 | 0 | 60.6 | 138.9 | 0 |

In 0.3.1, suspending 19 pages saved 89.8 MiB. From 0.4 onward, hidden pages already receive a low memory target before suspension. The 0.4 totals before and after suspension were 197 and 275 MiB. Resume took 44 ms in 0.3.1 and 18 ms in 0.4. History layout and filtering took 583 and 647 ms in 0.3.1 and 28 and 49 ms in 0.4. These are single observations. The newer filter includes deferred layout.

The archived first-frame measurement for 0.3 was 612 ms with a host WS of 110 MiB. Speed records in milliseconds were 7941/94/80/79, 9064/82/80/90 and 9367/84/79/86 for 0.2 and 6668/46/45/44 and 5832/40/40/47 for 0.3. Two old failure records lacked version and diagnostic information. See [PERF-01](BUGS.md).
