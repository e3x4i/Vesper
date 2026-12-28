# Vesper roadmap

These are proposals after 0.4.1. No release dates are assigned.

## Reliability

- Trace long first requests on slower storage. Compare equal profile locations and include both first render and immediate navigation. Retain diagnostics if [PERF-01](BUGS.md) recurs.
- Measure long sessions, real audio and media calls on test accounts, and the effect of memory pressure on suspended tabs. Preserve unsaved form input.

## Further work

- Distinguish history, cookies, site storage and cache controls. Specify session isolation and crash recovery before introducing private browsing.
- Extend the [WEB-01](BUGS.md) popup test across origins and opener policies.
- Check panels at higher DPI. Evaluate idle resource use for new animated scenes.
- Evaluate signing, installer options and update recovery. Keep portable archives independently verifiable.
- Assess extensions and sync separately for security and compatibility.
