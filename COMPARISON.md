# Vesper 0.4.1 vs Vesper CEF experimental

Keep WebView2 for the main build. CEF responded sooner when a URL was submitted immediately after window render, but the window itself appeared later. The median time from the internal startup timer to the first loaded local page was 54 ms longer with CEF. With 50 tabs the CEF build used 4.1 times as much private resident memory.

## Timings in milliseconds

| Measurement | WebView2 | CEF |
|---|---:|---:|
| Window rendered, fresh process | 435 | 619 |
| First navigation immediately after render | 233 | 61 |
| Startup through first page, measured end to end | 658 | 712 |
| First navigation after 1.65 s idle | 43 | 63 |
| Subsequent navigation, tabs 2–50 | 28 | 32 |
| Wake and read preserved form value | 23 | 21 |

Startup and first navigation are medians of three runs per condition with alternating engine order. The timer starts inside each process and excludes Windows process creation. Fresh profiles do not imply a cold OS file cache. Each metric is aggregated separately. Individual end-to-end times were 1172, 658, 658 ms for WebView2 and 728, 712, 679 ms for CEF. Small differences should be treated cautiously.

## Idle resource use

| State | WebView2 MiB | CEF MiB | WebView2 CPU | CEF CPU |
|---|---:|---:|---:|---:|
| 1 tab | 127.4 | 184.3 | 0.29% | 0.84% |
| 10 tabs | 167.6 | 437.0 | 0.13% | 0.32% |
| 20 tabs | 208.8 | 699.3 | 0.13% | 0.39% |
| 50 tabs | 363.2 | 1484.8 | 0.61% | 0.48% |
| 49 of 50 asleep | 530.2 | 1490.6 | 0.13% | 0.26% |
| After closing down to 1 tab | 184.2 | 785.9 | 0.06% | 0.10% |

Both engines retained the typed form value on wake. Sleeping lowered idle CPU at 50 tabs but did not reduce measured RAM. Freezing a page keeps its state in memory. The short sample after closing tabs cannot establish a leak. GPU readings rounded to 0.00% throughout the static test. This workload cannot compare video or interactive GPU performance.

## Reproduction and limits

Run `./tests/compare.ps1` from the experimental directory alongside Vesper 0.4.1. The harness builds separate test executables, using a copy of the stable sources for the baseline. Both use new synthetic profiles on the same drive and the same small loopback HTTP pages. Navigation completes when the expected title appears and the tab stops loading. Subsequent timings are the median of 49 navigations in one load run per engine, excluding the 350 ms pause between creating a tab and submitting its URL. Wake was sampled once per engine.

RAM is the sum of private working sets for the host and descendants at the end of a three-second sample after settling for 1.2 seconds. CPU is averaged over that interval and normalized across logical processors. GPU uses the busiest engine across the process group. One run per engine limits confidence in resource differences, especially small changes. Real sites, network delays, graphics workloads and longer idle intervals may give different results.

