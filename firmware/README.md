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

Phase 0 works on hardware: flashed through the ROM DFU bootloader, and LEDs
D1 (PA6) and D3 (PA7) blink. All three board variants build for
`thumbv7em-none-eabihf`. The physical board is an **STM32_F4VE Ver 3.6**
(silkscreen), so `board-f4ve` is the default. Phase 0 starts on the internal HSI
clock and toggles both LEDs, because Embassy's HSE startup loop has no timeout and
the 168 MHz / HSE configuration hung the board. The USB HID/CTAP2 authenticator
starts in Phase 3.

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
4 = TX/PA9. Do not connect the FTDI 5V pin while the board is USB-powered, and
use 3.3 V logic.

DFU gives no RTT logs. For development, an ST-Link/CMSIS-DAP on the 2x10 JTAG
header P1 is strongly preferred.

If `probe-rs` cannot connect, try a lower SWD speed and connect under reset.
Confirm the exact chip name with `probe-rs chip list | grep STM32F407`.

## Board pin selection

See `boards/dollatek-f407vet6/README.md` for the variant table, the verification
steps, and the full project pin assignment.

## Next

1. Confirm which physical board variant you have.
2. Run the blinky and confirm RTT logs appear.
3. Move to Phase 1 (entropy) or Phase 2 (crypto foundation) in `docs/04-roadmap.md`.
