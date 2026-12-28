# Vesper three-way comparison

Rust reached the first local page in 586 ms, 35% sooner than the stable build in this sample. Rust displayed its window earlier, leaving more WebView2 initialization to finish after the first URL was submitted. Its initial navigation alone took longer. At 50 tabs the Rust build used 18% less private resident memory than stable.

## Timings in milliseconds

| Measurement | WPF + WebView2 | WPF + CEF | Rust + WebView2 |
|---|---:|---:|---:|
| First rendered window | 652 | 993 | 191 |
| Navigation submitted at first render | 245 | 83 | 395 |
| Process launch through first page | 902 | 1081 | 586 |
| Navigation after 1.65 seconds of idle time | 48 | 57 | 33 |
| Subsequent navigations, tabs 2–50 | 35 | 34 | 29 |
| Wake through successful form read | 38 | 51 | 9 |

The clock for the window and end-to-end rows starts in the observer just before process launch. The first-render signal is WPF ContentRendered or the native initial window update. The navigation timer starts at submit and stops when the requested title appears and loading ends. This is an application milestone, not a first-paint measurement inside the page.

Startup and warm timings are independent medians from three fresh-profile launches per configuration with rotated execution order. Warm trials wait 1.65 seconds after the window appears. The three end-to-end readings in execution order were as follows.

| Measurement | WPF + WebView2 | WPF + CEF | Rust + WebView2 |
|---|---:|---:|---:|
| Individual runs | 1702, 902, 898 | 8878, 1081, 1031 | 586, 603, 579 |

The first CEF launch was an outlier and remains in the data. OS caches were not cleared. The older two-way report used an internal startup timer, so its numbers are not directly comparable.

## Private working set in MiB

| Measurement | WPF + WebView2 | WPF + CEF | Rust + WebView2 |
|---|---:|---:|---:|
| 1 tab | 119.2 | 171.3 | 68.4 |
| 10 tabs | 156.0 | 413.8 | 104.3 |
| 20 tabs | 204.1 | 738.4 | 146.9 |
| 50 tabs | 365.9 | 1836.5 | 299.8 |
| 49 of 50 asleep | 521.6 | 1692.2 | 465.7 |
| Back to 1 tab | 175.8 | 995.0 | 127.4 |

## Idle CPU as a percentage of total machine capacity

| Measurement | WPF + WebView2 | WPF + CEF | Rust + WebView2 |
|---|---:|---:|---:|
| 1 tab | 0.03 | n/a | 0.13 |
| 10 tabs | 0.26 | 0.19 | 0.35 |
| 20 tabs | 0.13 | 0.10 | 0.06 |
| 50 tabs | 0.22 | 0.45 | 0.26 |
| 49 of 50 asleep | 0.10 | 0.35 | 0.19 |
| Back to 1 tab | 0.06 | 0.00 | 0.13 |

## Interpretation

A standalone observer served identical HTTP pages on loopback and sampled each host plus all descendants. Every page contained a heading, input and link. The browser waited 350 ms between creating a new tab and submitting its address. The subsequent-navigation row is the median of the 49 submissions and excludes that pause. The observer allowed 1.2 seconds to settle before measuring CPU over three seconds and recording private working set at the end. The observer itself is excluded.

The table uses one complete 50-tab run per engine for the final configurations. The initial Rust prototype used 650.1 MiB with 50 tabs. The stable build already used WebView2's low-memory target for inactive, silent pages. After adding the same hint in Rust and restoring the normal target on selection, the 50-tab run measured 299.8 MiB. This is a single before/after observation. Only the Rust multi-tab workload was repeated for that change. The first-navigation trials never switched tabs and did not use the changed path. File-sharing errors interrupted the first CEF and Rust load attempts. The observer was updated to handle concurrent file access and those two load runs were restarted. Incomplete runs are excluded. All three retained the typed form value through sleep and wake. Suspending a page preserves its state. A snapshot immediately after suspending or closing many tabs cannot establish a memory leak or predict memory pressure behavior. GPU engine readings on static pages are insufficient to rank graphics performance.

The WPF builds have more features and a different default window size. Rust uses native controls and a static start page. The test compares these implementations as shipped with test hooks, not the languages in isolation. Timers, idle work, the lack of network latency and the simple pages limit generalization. External sites, long sessions, streaming and sign-in were not benchmarked.

## Disk footprint

The unpacked Rust package is 2.37 MiB, versus 5.17 MiB for stable and 374.13 MiB for CEF. Both WebView2 packages rely on the installed runtime. CEF includes Chromium. Build caches, development tools and profile data are excluded.

See [raw observations](results.txt) and [build instructions](README.md).
