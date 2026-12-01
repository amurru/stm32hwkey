# Firmware workspace

Rust `no_std` firmware for the STM32F407VET6 security-key project.

## Layout

- `common/` (`hwkey-common`): shared `no_std` building blocks. Module files are
  documentation placeholders until Phase 1/2.
- `fido2-key/`: first application. Currently a Phase 0 board-identification
  blinky with an embassy entry point, RTT logging and a panic handler.
- `signing-key/`, `cold-wallet/`: planned application directories.
- `boards/dollatek-f407vet6/`: board variant data and project pin assignment.
- `.cargo/config.toml`: target `thumbv7em-none-eabihf` and the probe-rs runner.
- `memory.x.reference`: reference linker map. The build uses embassy's `memory-x`
  feature to generate the real map from the selected chip.

## Status

Phase 0 works on hardware: flashed through the ROM DFU bootloader, LEDs D1
(PA6) and D3 (PA7) blink, and a USB CDC ACM device enumerates as `cafe:4001`.
All three board variants build for `thumbv7em-none-eabihf`. The physical board
is an **STM32_F4VE Ver 3.6** (silkscreen), so `board-f4ve` is the default. The
default clock is the 8 MHz HSE PLL at 168 MHz SYSCLK with the 48 MHz USB clock.

Phase 3 has started. The default build is a composite USB device:

- a FIDO2 HID interface (usage page `0xF1D0`, 64-byte reports) that implements
  the CTAPHID transport and answers CTAP2 `authenticatorGetInfo`;
- a CDC ACM console on `/dev/ttyACM0` for debugging.

`fido2-token -L` finds the device, `fido2-token -I /dev/hidraw0` reads GetInfo,
and `tools/fido2-hid-probe.py` exercises INIT, PING and GetInfo directly.
Entropy and crypto (Phases 1-2) are still required before real keys.

Crate versions were checked against the registry on 2026-11-30:
`embassy-stm32` 0.6.0 (feature `stm32f407ve` exists), `embassy-executor` 0.10.0,
`embassy-time` 0.5.1, `embassy-usb` 0.6.0, `ctap-types` 0.6.0.

## Build and flash

Default board is STM32F4VE (`board-f4ve`, LEDs PA6/PA7, active low):

```bash
cargo build -p fido2-key
cargo run -p fido2-key          # SWD via probe-rs, gives RTT logs
```

Other variants:

```bash
# DevEBox compact board, LED PA1
cargo run -p fido2-key --no-default-features --features board-devebox

# Core407V core board, external LED on PE1
cargo run -p fido2-key --no-default-features --features board-core407v
```

### Clock (8 MHz HSE)

The default build uses the 8 MHz HSE PLL: 168 MHz SYSCLK and the 48 MHz USB
clock. This is confirmed on the board: the LEDs blink at the same rate as the
HSI build.

```bash
cargo build -p fido2-key
../tools/flash-dfu.sh
```

If the HSE ever fails to start, build the HSI fallback. This disables the
`clock-hse` feature while keeping the F4VE board pins. Pass the ELF explicitly
so the flash script does not rebuild the default HSE image:

```bash
cargo build -p fido2-key --no-default-features --features board-f4ve
../tools/flash-dfu.sh firmware/target/thumbv7em-none-eabihf/debug/fido2-key
```

That build is LED-only, because USB needs the 48 MHz clock.

### USB interfaces

The default build has two interfaces on `cafe:4001`:

- **FIDO2 HID:** usage page `0xF1D0`, usage `0x01`, 64-byte reports. It speaks
  the CTAPHID transport and CTAP2 `authenticatorGetInfo`.
- **CDC ACM console:** `/dev/ttyACM0` for debug output and echo.

Build a HID-only image (no CDC) with:

```bash
cargo build -p fido2-key --no-default-features --features board-f4ve,clock-hse
```

#### FIDO2 HID test

```text
lsusb:            cafe:4001 hwkey FIDO2
hidraw node:      /dev/hidraw0
```

```bash
fido2-token -L
fido2-token -I /dev/hidraw0
python3 ../tools/fido2-hid-probe.py /dev/hidraw0
```

Expected: `fido2-token -I` prints the device versions and options, and the raw
probe reports `status=0x00` with the GetInfo CBOR. `/dev/hidraw*` is usually
root-only; use `sudo` or a udev rule.

The report descriptor and framing live in `src/hid.rs`, the CBOR writer in
`src/cbor.rs`, and the GetInfo response in `src/ctap.rs`.

#### USB CDC ACM console

The console enumerates as `/dev/ttyACM0`:

```text
lsusb: cafe:4001 hwkey FIDO2
port:  /dev/ttyACM0
```

```bash
picocom -b 115200 /dev/ttyACM0
# or: tio /dev/ttyACM0 -b 115200
```

The firmware sends `hwkey FIDO2 CDC console` on connect and echoes every byte.
A quick non-interactive test:

```bash
stty -F /dev/ttyACM0 115200 raw -echo
(timeout 3 cat /dev/ttyACM0 > /tmp/acm.out &)
sleep 0.5
printf 'hello-from-host\n' > /dev/ttyACM0
sleep 1
cat /tmp/acm.out
```

Enumeration and echo prove the 48 MHz USB clock. The `cafe:4001` VID/PID is a
test assignment. See `docs/09-console.md` for permissions and the UART fallback.

### Flashing without an SWD probe

The F4VE has no onboard debugger. Use the ROM DFU bootloader and the BT0 pin on
the J3 side header:

1. On the 2x24 side header that begins with four 3V3 pins, the next pin is **BT0**
   (pin 5), then **BT1** (pin 6), then four GND pins.
2. Jumper BT0 to any 3V3 pin, then reset or replug USB.
3. Confirm the bootloader: `lsusb | grep 0483:df11`.
4. Flash: `../tools/flash-dfu.sh`.
5. Remove the jumper and reset. LED D1 (PA6) should blink.

The F4VE also has a 4-pin ISP_COM header J6: 1 = 5V, 2 = GND, 3 = RX/PA10,
4 = TX/PA9. Do not connect the adapter 5V pin while the board is USB-powered, and
use 3.3 V logic.

DFU gives no RTT logs. For development, an ST-Link/CMSIS-DAP on the 2x10 JTAG
header P1 is strongly preferred.

If `probe-rs` cannot connect, try a lower SWD speed and connect under reset.
Confirm the exact chip name with `probe-rs chip list | grep STM32F407`.

### Serial console

The CDC ACM console is the default debugging path. The USART1 console is an
optional fallback while USB itself is under test. Full hardware and host
instructions, including FTDI and CP210x adapter identification, are in
`docs/09-console.md`. The firmware settings are fixed:

- USART1 on PA9 (TX) and PA10 (RX)
- 115200 baud, 8 data bits, no parity, 1 stop bit, no flow control
- 3.3 V TTL, common ground, adapter VCC left unconnected

The USART1 banner is not implemented yet; USB CDC already provides a banner and
an echo path.

### Troubleshooting

| Symptom | Check |
|---------|-------|
| `cargo run` says no probe found | Expected on this setup. Build with `cargo build` and flash with `../tools/flash-dfu.sh`. |
| `0483:df11` does not appear | BOOT0 jumper on J3 pins 3-5, data-capable USB cable, another USB port, `dmesg`. |
| `dfu-util` warns `Invalid DFU suffix signature` | Harmless for a raw `.bin`. |
| `dfu-util` reports `dfuERROR ... firmware is corrupt` | Normal when the ROM bootloader has no runtime app; `dfu-util` clears it and continues. |
| Board still in DFU after flashing | BOOT0 is still high. Remove the jumper and press reset. |
| First enumeration times out once | The host can log `device descriptor read/64, error -110` while the device settles after a DFU leave. Replug if it does not retry successfully. |
| Board boots but no LED | Check the board feature and LED pin first. The F4VE uses PA6/PA7; the Core407V variant uses PE1. If those are right, the HSE/PLL setup is the next suspect. |
| LED never lights with the right polarity | The F4VE LEDs are active low; check the `Level::High` initial state and the selected board feature. |
| `fido2-token -L` shows nothing | Confirm `lsusb` shows `cafe:4001` and `dmesg` says `hid-generic ... hidraw0`. Check the report descriptor. |
| `fido2-token -I` reports `caps ... nocbor` | The CTAPHID_INIT capability byte is missing `0x04` (CBOR). Without it libfido2 falls back to U2F. |
| `fido2-token -I` fails after GetInfo | The response must be `0x00 || CBOR`. A bare CBOR map is read as a nonzero status. |
| `fido2-token` says permission denied | `/dev/hidraw*` is root-owned; use `sudo` or add a udev rule. |
| Raw hidraw probe times out for some channels | Linux hidraw writes need a leading report ID byte (`0x00` here). Without it, packets starting with `0x00` are shifted by one byte. |
| Garbage on the serial console | Wrong baud rate, wrong clock, or TX/RX not crossed. |
| Serial port missing | Charge-only cable, missing `ftdi_sio`/`cp210x` module, or permissions. See `docs/09-console.md`. |

## Board pin selection

See `boards/dollatek-f407vet6/README.md` for the variant table, the verification
steps, and the full project pin assignment.

## Next

1. Start Phase 1 (entropy) and Phase 2 (crypto). Real key material needs the
   entropy and crypto foundation.
2. Then implement CTAP2 `makeCredential` and `getAssertion` with the button as
   user presence.
3. Optional: add the USART1 console as a USB debugging fallback.
4. Add an HSE timeout and HSI fallback for robustness.
