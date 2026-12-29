# Vesper Rust 0.4.1 Fix 1

## Sleep and private resident memory

| 20 local tabs, 19 inactive | Before (MiB) | First sleep sample (MiB) | Later (MiB) | Private bytes before → later (MiB) |
| --- | ---: | ---: | ---: | ---: |
| Normal + TrySuspend | 359.8 | 363.5 | 357.7 | 936.9 → 886.5 |
| Low + TrySuspend | 201.7 | 271.7 | 268.2 | 933.9 → 854.9 |
| Low + lifecycle freeze (current) | 210.9 | 278.6 | 273.9 | 938.1 → 885.9 |

Low substantially reduced resident memory before sleep. Both suspension methods then increased the WebView2 child processes' private working sets by a similar amount. The Rust host stayed at 3.4 MiB for TrySuspend with Low and at 3.3 MiB for freeze. Without the Low hint, the working set was already higher and the same jump was absent. Private bytes fell in each trial. These observations are consistent with previously nonresident memory becoming resident again during the transition. They do not identify a particular internal Chromium allocation or establish a leak. Changing the freeze method did not eliminate the effect.

With 50 tabs in the current configuration, private working set went from 378.3 to 528.4 and then 532.4 MiB. Private bytes fell from 1790.3 to 1704.1 MiB. Closing 49 tabs left 175.1 MiB resident in the first sample. Selecting Never under Settings → Tabs keeps the Low hint for eligible hidden pages but does not freeze background scripts.

## Timing and method

The median of three new-profile launches was 460 ms to the UI ready message, 28 ms for the first submitted URL and 489 ms from launch to the first loaded local page. A further three launches with 1.65 seconds of idle time gave a median navigation of 28 ms. The 50-tab run had a median of 22 ms from submit to ready across 49 further pages, excluding a 350 ms pause after tab creation. Wake through reading the preserved form took 10 ms. The 200 ms timer counter advanced by one across the sleep and wake boundary and resumed ticking afterward.

The observer measures host and descendant processes, excluding itself. The first sleep sample follows a 1.2-second settling period and a three-second sample. The later reading adds a 15-second wait and another sampling interval. Private working set measures private RAM currently resident. Private bytes measure private committed memory. Measurements were single runs per load condition using synthetic profiles, a loopback server and simple HTML. Idle CPU figures were small and noisy. The test does not represent complex sites, long sessions or video playback.

Run `./build.ps1 -Stage -Bench` then `./tests/memory.ps1 -Runs @('cold','warm','cold','warm','cold','warm','normal','suspend','freeze','load50')` in PowerShell. See [raw results](results.txt).
