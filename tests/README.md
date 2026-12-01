# Tests and hardware-in-the-loop notes

Host-side unit tests live next to the Rust crates (`cargo test`). This directory
holds manual/integration records.

## Test run template

```text
Date:
Firmware commit/hash:
Board: DollaTek STM32F407VET6 (board config revision:)
Probe: ST-Link / CMSIS-DAP / other:
USB cable/port:
Supply voltage:
Entropy raw-screen result:
Commands run:
Observed result:
Notes / anomalies:
```

## Per-phase checks

See `docs/07-testing.md` for the detailed test list. Record any failing case
here so the next session can reproduce it.
