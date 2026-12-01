# STM32 Hardware Security Keys (educational)

An educational project for building several kinds of hardware security keys on a
**DollaTek STM32F407VET6** board, written in **Rust**.

> **Scope: learning only.** The STM32F407 has no secure element and no hardware
> RNG. Entropy will come from a DIY avalanche-diode circuit. Do not use this
> project with real accounts, real funds, or any key you actually care about.

## What we are building

| # | Key type | What it does | Status |
|---|----------|--------------|--------|
| 1 | FIDO2 / WebAuthn authenticator | USB HID dongle: register and log in to web services | First milestone |
| 2 | Detached signing key | Host sends a file hash; device signs it after local confirmation | Planned |
| 3 | Crypto cold wallet | BIP32 addresses and transaction hashes, testnet/regtest only | Planned |
| 4 | Other key types | OpenPGP card, PIV, SSH `sk-*` keys, TOTP vault, code-signing root | Ideas |

## Decisions made so far

- **Language:** Rust. Embedded HAL (`embassy` family), RustCrypto for crypto, no heavy RTOS.
- **Board:** **STM32_F4VE Ver 3.6** (silkscreen), black DollaTek/DevEBox board. 512 KB flash, 192 KB SRAM, LQFP100, LEDs PA6/PA7, buttons PA0/PE4/PE3.
- **First milestone:** a minimal FIDO2/WebAuthn USB HID authenticator.
- **Entropy:** reverse-biased diode avalanche noise sampled on PC0 (ADC) or PE0
  (comparator/GPIO), debiased and whitened in software, then used to seed a DRBG.
  See `docs/05-entropy-design.md`.
- **Target:** `thumbv7em-none-eabihf` (Cortex-M4 with FPU).

## Repository map

```text
docs/                 research, architecture, threat model, roadmap, ADRs
  decisions/          architecture decision records
firmware/             Rust workspace (embedded)
  common/             shared crypto, storage, transport, UI helpers
  fido2-key/          first application: CTAP2 authenticator
  signing-key/        second application (placeholder)
  cold-wallet/        third application (placeholder)
  boards/             board-specific pin configs
host/                 host-side CLIs and test drivers
tools/                entropy capture/screening and provisioning helpers
hardware/             circuit notes and connector/pin documentation
tests/                integration and hardware-in-the-loop notes
```

## Getting started

1. Install Rust and the target: `rustup target add thumbv7em-none-eabihf`. `probe-rs` is optional until you have an SWD probe.
2. Read `docs/01-hardware.md`; this board is the STM32_F4VE Ver 3.6 layout.
3. Build and flash the Phase 0 blinky:
   `cd firmware && cargo build -p fido2-key`, then `../tools/flash-dfu.sh`
   (the script finds the repository root itself) with BOOT0 jumpered to 3V3.
   See the DFU steps below.
   For the compact DevEBox use `--no-default-features --features board-devebox`;
   for Core407V use `--no-default-features --features board-core407v` and wire an
   external LED on PE1.
4. Prepare the serial console: identify your FTDI or CP210x adapter, run a
   loopback test, then wire it to J6. See `docs/09-console.md`.
5. Read `docs/05-entropy-design.md` before building the diode circuit.
6. Work through `docs/04-roadmap.md` one phase at a time.
7. Use `docs/07-testing.md` to validate each phase before moving on.

### Flashing without an SWD probe

1. On J3, the side header that starts with four 3V3 pins, fit a jumper across
   pins 3-5 (3V3 to BT0).
2. Reset or replug USB and confirm `lsusb | grep 0483:df11`.
3. Run `./tools/flash-dfu.sh`.
4. Remove the jumper and reset.

> **Status:** Phase 0 is confirmed on hardware: the ROM DFU flash works and LEDs
> D1 (PA6) and D3 (PA7) blink on the STM32_F4VE Ver 3.6. The HSE crystal is
> marked `8.000`, and USB DFU proves it oscillates, so the 168 MHz / 48 MHz PLL
> is the next test. It is available behind `--features clock-hse`. The earlier
> no-LED result came from flashing the Core407V image (LED PE1), not from an HSE
> hang. Flashing needs no probe: use `tools/flash-dfu.sh` with BOOT0 on J3.
> The next step is a USART1 console (FTDI or CP210x on J6, see `docs/09-console.md`)
> and the 8 MHz HSE PLL test.
> Crate versions were verified against the registry on 2026-11-30: embassy 0.6.0,
> embassy-executor 0.10.0, embassy-time 0.5.1.

## Safety and threat model

Read `docs/03-threat-model.md`. In short: this board cannot protect a key against
someone who has physical access and a debug probe, and the DIY entropy source is
not certified. Everything here is for learning how the protocols and hardware fit
together, not for real-world key custody.

## License

MIT, see `LICENSE`. Adjust it if you want a different license.
