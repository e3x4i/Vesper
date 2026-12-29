# Vesper issue log

## 0.4.1 findings

**PERF-03 · First navigation.** The former benchmark created a new WebView2 profile under the checkout on a USB disk. Production stores its profile under Local AppData on the system NVMe volume. A new synthetic profile on that volume removed most of the delay even in 0.4. Version 0.4.1 starts preloading at window handle creation, configures the controller before navigation and decodes the built-in wallpaper in parallel with the window. The workspace benchmark is still available. See [measurements](PERFORMANCE.md).

**RAM-03 · Resident memory after sleep.** Reproduced on 20 loopback pages with a separate awake control. Private renderer working set rose while private committed bytes fell slightly. Calling TrySuspendAsync directly also reproduced the effect. Removing the duplicate low-memory request avoided redundant work but did not eliminate the increase. The renderer's internal reason for touching those pages remains unverified. The Tabs panel explains the tradeoff. Never keeps the low-memory target without requesting sleep. No forced working-set trimming or page disposal is used.

**Language.** All Vesper controls use US English, including restored blank tabs. Browser-owned WebView2 dialogs are requested in English. The Windows file picker, third-party content, downloaded filenames, custom bookmarks, site titles and notes remain under their respective owners' control.

The latest staged run passed 96 checks with exit code 0. Tests use synthetic profiles and a loopback server. They do not test real calls, credentials or payment services.

## 0.4 regressions covered by Verify.cs

| ID | Finding and correction | Regression check |
| --- | --- | --- |
| NAV-01 | Stop used to leave an initialization continuation alive. Detaching invalidates it. | Stop before Core is available. The server must never receive the canceled request. |
| NAV-02 | A late completion could overwrite a newer navigation. Events now use NavigationId and distinguish pending and committed addresses. | Hold A and B, supersede A, and check B’s pending address, loading state and final title. |
| DATA-01 | Unsupported explicit schemes could reach search. Reject them before search. Only actual loopback addresses and localhost infer HTTP. | Test mailto, tel, data, localhost, ports, 127.0.0.1, 127.docs.example and site search. |
| DATA-02 | The clear button depended only on the history list. It also considers the closed-tab stack now. | Remove the final row. Confirm clearing in English. Check that bookmarks survive. |
| DATA-03 | A null list reset the whole profile. Repair each list independently. | Load missing, null and empty lists. Preserve notes and bookmarks. Keep a backup of malformed JSON. |
| UI-01 | The shared search box lost drafts. Blank tabs now own separate in-memory drafts. | Switch between two drafts and back. |
| UI-02 | Downloads selected a different website. The home panel shows recent session downloads instead. | Open downloads on a blank tab and check selection. |
| UI-03 | Settings search missed exact labels. Its index uses the visible names and keyboard commands. | Search for Accent color and Close tab. |
| UI-04 | Bright accents could have white text. Text now follows relative luminance. | Check dark ink on #00F000. |
| UI-05 | Particle trajectories kept their initial bounds. The particle layer scales with the window. | Resize, check coverage and inverse dot scaling, pause and resume. |
| UI-06 | Home controls had hardcoded colors. They now share the theme palette. | Switch Graphite, Light and Black. Inspect home, icon colors, clock and wallpaper shading. |
| UI-07 | The old minimum tab width caused overflow. The strip now divides physical pixels and collapses captions. | Fit 21 and 80 tabs, then restore the title and close button on one tab. |
| PERF-02 | Every keystroke built 300 history rows. The list now recycles visible rows and combines pending filter updates. | Verify virtualization, 300 matches and the final rapid query. |
| RAM-01 | Even denied media requests could block sleep. Recheck decisions and reset on new documents. | Simulate grant and denial, confirm suspension, then verify form data after resuming. |
| RAM-02 | Unused controllers and the reopen stack had no lifetime limit. | Minimize, expire the spare, and check the newest 50 of 51 entries. |

**RAM-01 limitation.** Vesper may keep a tab awake when a media permission is granted or unresolved even after a call ends. This avoids interrupting a possible live call.

**WEB-01 · Popup sign-in.** Separate navigation in 0.3.1 lost the opener relationship. A user-initiated HTTP(S) popup now receives an unused WebView2 from the same profile. During testing, WebView2 WPF attempted to close the entire host before forwarding the page's close request. The host waits one dispatcher turn so the tab can handle the request. Local tests verify unsolicited popup blocking, opener access, postMessage, child close and return to the parent even with another neighboring tab. Actual services may impose different policies.

**PERF-01 · Historical navigation failures.** Two old speed records said only “load failed”. The version and cause cannot be reconstructed. Speed.cs now logs the version, tab number, elapsed time, loading and failure states, Core availability and exception type without recording addresses. Run ./tests/speed.ps1 and compare only new log lines.

## Reproduction notes

The original 0.3.1 audit passed 32 checks before revealing the above missing scenarios. The first 0.4 run passed 92 checks. The PNG site icon test uses a locally served image. An inline SVG data URL was not confirmed. Missing or invalid favicons fall back to a built-in glyph.

Keep issue IDs, version, cause, reproduction steps and observed results together. Future work belongs in [the roadmap](ROADMAP.md).
