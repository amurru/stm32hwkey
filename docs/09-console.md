# Serial console and USB-serial adapters

A UART console is the cheapest debugging tool for this board. DFU flashing gives
no logs, and there is no SWD probe, so without a console a silent hang is
indistinguishable from a crash, a wrong LED pin, or a clock that never starts.

The console also gives us a second flashing path: the STM32 ROM serial
bootloader on USART1. That is a useful fallback if USB DFU ever stops working.

## USB CDC ACM console (default build)

The default firmware exposes a composite USB device on the same connector used
for DFU and the FIDO2 interface. On this board it is confirmed working:

```text
lsusb: ID cafe:4001 hwkey hwkey FIDO2
port:  /dev/ttyACM0
```

The FIDO2 HID interface is on the same device (`/dev/hidraw0`); the CDC ACM
console is the debug path. Build with
`--no-default-features --features board-f4ve,clock-hse` to drop the console and
keep HID only.

Open it like any serial port:

```bash
picocom -b 115200 /dev/ttyACM0
# or: tio /dev/ttyACM0 -b 115200
```

The firmware sends `hwkey FIDO2 CDC console` when the host opens the port and
echoes every byte it receives. A simple echo test:

```bash
stty -F /dev/ttyACM0 115200 raw -echo
(timeout 3 cat /dev/ttyACM0 > /tmp/acm.out &)
sleep 0.5
printf 'hello-from-host\n' > /dev/ttyACM0
sleep 1
cat /tmp/acm.out
```

The USB CDC interface requires the 48 MHz USB clock, which comes from the HSE
PLL. Enumerating and echoing proves the clock tree is correct. The VID/PID
`cafe:4001` is a test ID, not a production assignment.

The UART sections below are still useful when USB is broken or when debugging
the USB stack itself. They are also the fallback flashing path.

## What the board expects

- USART1, 3.3 V TTL levels, **115200 8N1**, no flow control.
- Header **J6**, silkscreen `ISP_COM`, 4 pins:

| J6 pin | Board signal | Connect to adapter |
|--------|--------------|--------------------|
| 1 | +5V (tied to USB VBUS) | leave open |
| 2 | GND | GND |
| 3 | PA10 / USART1_RX | adapter TX |
| 4 | PA9 / USART1_TX | adapter RX |

The data lines cross: the adapter transmits into the board's RX pin, and the
board transmits into the adapter's RX pin.

Rules that prevent damage:

- **Common ground is mandatory.** Connect GND first, before TX/RX.
- **Do not connect the adapter VCC/5V pin** while the board is powered over USB.
  J6 pin 1 is directly tied to USB VBUS on this board, so the adapter and the USB
  host would fight over the 5 V rail.
- **3.3 V logic only.** A 5 V TTL output is outside the board's 3.3 V logic
  level and can damage non-5V-tolerant pins. If the adapter is 5 V only, use a
  level shifter or buy a 3.3 V adapter.
- Never try to power the board from the adapter. A USB-serial adapter supplies
  tens of milliamps; the board needs more.

## Identify the adapter before wiring it

Plug in the adapter alone, with nothing connected to the board, and identify it.

```bash
lsusb
dmesg | tail -20
ls -l /dev/serial/by-id/
```

### FTDI (vendor ID `0403`)

Common IDs:

| USB ID | Chip | Notes |
|--------|------|-------|
| `0403:6001` | FT232R / FT232RL | most common blue or red 6-pin module |
| `0403:6015` | FT231X | 3.3 V only, small modules |
| `0403:6014` | FT232H | high-speed, usually 3.3 V I/O |
| `0403:6010` | FT2232C/D | dual channel, two ttyUSB ports |

```bash
lsusb | grep -i 0403
# expected example: 0403:6001 Future Technology Devices International, Ltd FT232 Serial (UART) IC
```

The kernel driver is `ftdi_sio` and the port is usually `/dev/ttyUSB0`.

Voltage: many FT232RL modules have a **3.3 V / 5 V jumper**. It selects VCCIO and
the VCC output. Set it to **3.3 V** and measure VCC to GND with a multimeter
before connecting TX/RX. If the module has no jumper or you cannot tell what it
does, leave VCC unconnected and use only GND, TX and RX. The signal levels still
need to be 3.3 V; measure the idle TX pin, which should sit near 3.3 V.

The 6-pin header order is **not standardized** between vendors. Read the
silkscreen or trace the pins. A common order is `DTR, RX, TX, VCC, CTS, GND`,
but do not trust a photo of a different board.

If the header is unlabeled, identify the pins with a multimeter and a loopback:

1. GND has continuity to the USB connector shell.
2. VCC reads about 3.3 V or 5 V to GND. Do not connect this pin to the board.
3. TX idles at the logic high level (near VCCIO) and pulses when data is sent.
4. RX is an input and floats. On some adapters it is pulled high.
5. Short the two candidate data pins together and run the loopback test. If
   characters echo, you have found TX and RX. They are interchangeable in the
   loopback, but the direction still matters when connecting the board.
6. DTR, RTS and CTS are control lines. Leave them unconnected.

Counterfeit FT232R chips exist. Symptoms are a device that appears and
disappears, or `dmesg` messages such as `failed to read latency timer`. If that
happens, try another adapter.

### Silicon Labs CP210x (vendor ID `10c4`)

Common ID:

```bash
lsusb | grep -i 10c4
# expected example: 10c4:ea60 Silicon Labs CP210x UART Bridge
```

`10c4:ea60` covers CP2102, CP2104 and similar single-channel bridges. The kernel
driver is `cp210x`, and the port is usually `/dev/ttyUSB0`.

Most CP2102 modules use 3.3 V I/O. Some expose both a 3.3 V pin and a 5 V pin,
and a few have a 3.3 V / 5 V jumper. Use **3.3 V**, leave the 5 V pin open, and
measure the idle TX voltage if the labeling is unclear.

The same USB ID is used by the CP2102 soldered onto many ESP32 and NodeMCU
boards. If more than one `10c4:ea60` device is present, use the stable path from
`/dev/serial/by-id/` instead of guessing between `ttyUSB0` and `ttyUSB1`.

### Other adapters

CH340 (`1a86:7523`) and PL2303 (`067b:2303`) adapters also work if they are
3.3 V. Many CH340 boards are 5 V, so measure first. Avoid adapters that only
output RS-232 levels (for example old DB9 ports); those use +/-12 V and will
destroy the MCU pin.

## Test the adapter alone with a loopback

Before touching the board, short the adapter's **TX and RX** pins together with
a jumper wire. Then:

```bash
# pick your port from /dev/serial/by-id if you have several
picocom -b 115200 /dev/ttyUSB0
```

Type some characters. With the loopback in place they should appear on screen.
Exit `picocom` with `Ctrl-A` then `Ctrl-X`.

If `picocom` is not installed, any of these work:

```bash
tio /dev/ttyUSB0 -b 115200        # auto-reconnects, nice for repeated resets
screen /dev/ttyUSB0 115200        # exit with Ctrl-A K
minicom -D /dev/ttyUSB0 -b 115200 # exit with Ctrl-A X
```

A scripted loopback check:

```bash
stty -F /dev/ttyUSB0 115200 raw -echo
cat /dev/ttyUSB0 &
printf 'loopback test\n' > /dev/ttyUSB0
# the line should be printed by cat; then kill the background cat
```

If nothing comes back, the adapter, cable, driver or permissions are wrong.
Fix that before wiring the board, otherwise you will debug two unknowns at once.

## Host permissions

On Debian/Ubuntu the serial device belongs to the `dialout` group; on Arch and
some other distributions it is `uucp`. Check the group:

```bash
ls -l /dev/ttyUSB0
# crw-rw---- 1 root dialout 188, 0 ... /dev/ttyUSB0
```

Add yourself once and log out and back in:

```bash
sudo usermod -aG dialout "$USER"
# or: sudo usermod -aG uucp "$USER"
groups   # verify after re-login
```

A temporary alternative for a single session is `sudo chmod a+rw /dev/ttyUSB0`,
but do not make that permanent.

If opening the port fails with `Device or resource busy`, another program holds
it:

```bash
fuser -v /dev/ttyUSB0
```

ModemManager is a common culprit on desktops. Stop it for the session, or add a
udev rule that ignores this adapter.

Useful stable path, which survives `ttyUSB` renumbering:

```bash
ls -l /dev/serial/by-id/
# example: usb-FTDI_FT232R_USB_UART_A50285BI-if00-port0 -> ../../ttyUSB0
```

## Wiring the board

With the adapter tested and the board unpowered:

1. Adapter GND to J6 pin 2.
2. Adapter TX to J6 pin 3 (board RX, PA10).
3. Adapter RX to J6 pin 4 (board TX, PA9).
4. Leave J6 pin 1 (+5V) open.
5. Power the board over USB and open the port at 115200 8N1.

Sanity checks with a multimeter before powering:

- J6 pin 1 to GND should read about 5 V once USB is connected.
- J6 pin 2 should have continuity to the USB connector shell and to the board
  ground.
- On the adapter, the idle TX line should sit near 3.3 V.
- J6 pin 3 and pin 4 are signal pins, not power pins. Do not expect a stable
  voltage on them, and never drive 5 V into them.

For the very first connection, a 1 kOhm resistor in series with the adapter TX
line limits damage if something is miswired. It does not noticeably degrade
115200 baud.

Do not connect DTR, RTS or CTS. This board has no auto-reset circuit, and those
lines are not needed.

## Firmware side

The default firmware now exposes a USB CDC ACM console (see the top of this
document). The USART1 console is a future fallback for when USB itself needs
debugging. If we add it, it should provide:

- USART1 on PA9 (TX) and PA10 (RX), 115200 8N1, no flow control.
- A boot banner with the build profile, reset cause, selected clock source and
  HSE startup result.
- Optional periodic status lines (heartbeat, button state) while debugging.

Implementation notes:

- `defmt` logs go over RTT, which needs an SWD probe. To print over UART, use
  `embassy_stm32::usart::Uart` and `core::fmt::Write` (or add a `defmt-serial`
  transport later). Keep the two paths separate.
- Keep the console behind a cargo feature or a debug build. Release builds of a
  security key should not print diagnostics, and must never print key material.
- USB CDC is already the first console milestone: flash over DFU, open
  `/dev/ttyACM0`, see the banner and the echo.

## Serial bootloader fallback (ISP over USART1)

The STM32F407 ROM bootloader also supports USART1, so the adapter can flash the
board if USB DFU is unavailable. This is documented in ST AN2606.

Boot mode pins on this board:

| BT0 (J3 pin 5) | BT1 (J3 pin 6) | Boot mode |
|----------------|----------------|-----------|
| 0 | x | user flash (normal) |
| 1 | 0 | system memory (ROM bootloader: USB DFU or USART1 ISP) |
| 1 | 1 | internal SRAM |

The side header makes this easy: pins 3 and 5 are in the same column, as are
pins 4 and 6, so a standard 2-pin jumper across **3-5** sets BOOT0=1, and a
jumper across **4-6** sets BOOT1=1. Remove both for normal boot.

USART1 bootloader facts:

- Pins PA10 (RX) and PA9 (TX), the same J6 header.
- 8 data bits, **even parity**, 1 stop bit (8E1), not 8N1.
- Auto-baud; the host sends `0x7F` first. `stm32flash` defaults to 57600 8E1,
  which is a safe rate. The USART bootloader protocol supports up to 115200 in
  ST's testing, but 57600 is plenty for this image.

Procedure:

1. Connect the adapter to J6 as above.
2. Jumper BOOT0 to 3V3 (J3 pins 3-5), leave BOOT1 low (no jumper on 4-6).
3. Reset or replug USB.
4. Confirm the bootloader responds:

   ```bash
   stm32flash /dev/ttyUSB0
   ```

   This prints the bootloader version and the chip ID. If it prints nothing,
   check the adapter wiring, the parity setting and the BOOT0 jumper.

5. Flash a raw binary:

   ```bash
   stm32flash -b 57600 -m 8e1 -w /tmp/fido2-key.bin -v -g 0x0 /dev/ttyUSB0
   ```

   `-g 0x0` starts execution at the beginning of flash after a verified write.
   `-m 8e1` is the bootloader's serial format; it is also the default.

6. Remove the BOOT0 jumper and reset.

Notes:

- `stm32flash` speaks the ST bootloader protocol, not plain text. Opening the
  port in a terminal after reset shows nothing. That is expected.
- The ROM bootloader ignores the normal application. The board will not run
  until BOOT0 is low again.
- USB DFU remains the primary path because it is faster and needs no adapter.
  Serial ISP is the backup.
- Install `stm32flash` from your distribution, or build it from
  https://sourceforge.net/projects/stm32flash/.

## Troubleshooting

| Symptom | Likely cause and check |
|---------|------------------------|
| `/dev/ttyUSB0` does not appear | charge-only USB cable, missing `ftdi_sio`/`cp210x` module, or a dead adapter. Check `lsusb` and `dmesg`. |
| Port exists but nothing echoes in loopback | TX/RX not actually shorted, wrong port, or permissions. Try `sudo` once to rule out permissions. |
| Loopback works, board prints nothing | TX/RX not crossed, no common ground, or the firmware has no console yet. Measure J6 pin 4 (board TX) after reset; it should pulse if the firmware prints. |
| Garbage characters | Wrong baud rate, wrong clock, or a 5 V/3.3 V level problem. Recheck 115200 8N1. |
| Only the first character appears, then nothing | Adapter misses edges at that baud, or a bad jumper wire. Try a shorter wire. |
| Board resets when the adapter is connected | Adapter VCC is connected, or DTR/RTS is wired to reset. Use GND, TX, RX only. |
| `stm32flash` reports no response | BOOT0 not high, BOOT1 not low, wrong port, or the adapter is not passing 8E1. |
| `Device or resource busy` | Another terminal, ModemManager, or a background `cat` still holds the port. |
| Device appears and disappears | Suspect a counterfeit FTDI chip, a bad cable, or USB power problems. |

## References

- ST AN2606, STM32 system memory boot mode (USART1, 8E1, auto-baud):
  https://www.st.com/resource/en/application_note/an2606-introduction-to-system-memory-boot-mode-on-stm32-mcus-stmicroelectronics.pdf
- stm32flash: https://sourceforge.net/projects/stm32flash/
- FT232R datasheet (VCCIO and 3.3 V/5 V selection):
  https://www.ftdichip.com/Support/Documents/DataSheets/ICs/DS_FT232R.pdf
- CP210x USB to UART bridge:
  https://www.silabs.com/interface/usb-bridges/classic/device.cp2102
- Linux serial groups and udev: check `man udev` and your distribution docs.
