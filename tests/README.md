# Tests and hardware-in-the-loop notes

Host-side unit tests live next to the Rust crates (`cargo test`). This directory
holds manual/integration records.

## Test run template

```text
Date:
Firmware commit/hash:
Board: STM32_F4VE Ver 3.6 (board config revision:)
Flash path: DFU over USB / USART1 ISP / SWD probe
Probe or adapter: ST-Link / CMSIS-DAP / FTDI FT232R / CP210x / other:
USB cable/port:
Supply voltage:
Console port and settings: /dev/ttyACM0 (USB CDC) or /dev/ttyUSB0, 115200 8N1
Entropy raw-screen result:
Commands run:
Observed result:
Notes / anomalies:
```

## Per-phase checks

See `docs/07-testing.md` for the detailed test list. Record any failing case
here so the next session can reproduce it.
