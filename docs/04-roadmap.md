# Roadmap

Each phase should end with something you can demonstrate and test. Do not skip
the boring phases: entropy and storage bugs are much harder to find later.

## Current focus

Phase 0 is done: the board is identified, DFU flashing works, the LEDs blink,
and the 8 MHz HSE PLL runs at 168 MHz SYSCLK with the 48 MHz USB clock
configured. The next work is:

1. **Console.** Wire the adapter to J6 and add a USART1 boot banner. It makes
   the USB work and the entropy work much easier. Steps are in
   `docs/09-console.md`.
2. **USB enumeration.** Add a minimal USB device and confirm the host sees it.
   This also validates the 48 MHz clock. Then move on to the HID/CTAP2 stack.

The console is optional, but it is the cheapest way to see what the firmware is
doing while the USB stack is still primitive.

## Phase 0 - Toolchain and board bring-up

- [x] Install Rust, `thumbv7em-none-eabihf`, and `probe-rs`.
- [x] Add the board-selectable blinky (`fido2-key`, `board-*` features).
- [x] Verify all three board variants build for `thumbv7em-none-eabihf`.
- [x] Use embassy `memory-x` for the correct 512 KB flash / 192 KB SRAM map.
- [x] Identify the physical board variant: STM32_F4VE Ver 3.6, LEDs PA6/PA7, buttons PA0/PE4/PE3.
- [x] Flash through the ROM DFU bootloader and confirm the LEDs blink.
- [ ] Wire a USB-serial adapter to J6 `ISP_COM` and pass a loopback test (`docs/09-console.md`).
- [ ] Add a USART1 console at 115200 8N1 with a boot banner (clock source, reset cause).
- [x] Read the Y2 marking and confirm the HSE frequency: `8.000` MHz.
- [x] Test the 8 MHz HSE PLL at 168 MHz SYSCLK and confirm the LEDs.
- [ ] Validate the 48 MHz USB clock by enumerating a USB device.
- [ ] Add an HSE timeout and HSI fallback for robustness.
- [ ] Smoke-test the USART1 ROM bootloader with `stm32flash` as a DFU backup.
- [ ] Add RTT logging with an SWD probe (optional; DFU and UART work without it).
- [ ] Optionally replace the UART console with USB CDC ACM once USB is up.

**Exit:** you can blink the correct LED, see boot logs over the console, and
reflash without drama over DFU (or serial ISP). The 168 MHz clock runs from the
verified 8 MHz HSE, and a USB device enumerates at 48 MHz.

## Phase 1 - Entropy source

- [ ] Assemble the avalanche-diode circuit (`docs/05-entropy-design.md`).
- [ ] Stream raw bits to the host and run `tools/entropy/capture_and_screen.py`.
- [ ] Implement health tests (repetition count, adaptive proportion, basic bias).
- [ ] Implement whitening (hash accumulate) and a DRBG; seed once at boot.
- [ ] Add host-side tests with fixed input vectors so behavior is reproducible.

**Exit:** raw bits look non-constant under screening, and the DRBG passes
deterministic test-vector checks. No key has been generated yet.

## Phase 2 - Shared crypto and storage foundation

- [ ] SHA-256, HMAC-SHA-256, CBOR encode/decode, COSE key structures.
- [ ] ECDSA P-256 sign/verify with known test vectors.
- [ ] Flash key slots: write, read, CRC, wear leveling skeleton.
- [ ] Confirmation state machine for button presses.

**Exit:** host-side tests pass against standard vectors; device can store and
retrieve a test key slot.

## Phase 3 - Minimal FIDO2/WebAuthn

- [ ] USB HID descriptor with usage page `0xF1D0`, 64-byte reports.
- [ ] CTAP2 `makeCredential` (non-resident key, ECDSA P-256, `none` attestation).
- [ ] CTAP2 `getAssertion` with user-presence button.
- [ ] Test with `python-fido2` / `libfido2` and a throwaway web account.

**Exit:** register and authenticate successfully against a real relying party.

## Phase 4 - FIDO2 hardening

- [ ] Resident keys and credential management basics.
- [ ] ClientPIN / user verification.
- [ ] Packed self attestation, then a per-device attestation key.
- [ ] Error handling, timeouts, malformed input fuzzing.

**Exit:** documented behavior for PIN, resident keys, and error cases.

## Phase 5 - Detached signing key

- [ ] Host CLI: hash a file, send digest over USB serial, receive signature.
- [ ] Ed25519 deterministic signing on device.
- [ ] Button confirmation; display or LED feedback of what is being signed.
- [ ] Verify signatures on the host with an independent library.

**Exit:** verifiable signature for an arbitrary file, no private key on host.

## Phase 6 - Cold wallet (testnet only)

- [ ] BIP39 seed handling and BIP32 derivation (secp256k1, SLIP-0010 if needed).
- [ ] Address derivation for testnet (P2PKH, then segwit if time allows).
- [ ] Sign a fixed transaction hash or minimal PSBT with on-device confirmation.
- [ ] Host CLI builds and broadcasts to testnet/regtest.

**Exit:** a testnet transaction signed entirely by the board.

## Phase 7 - Extra key types and hardening

- [ ] OpenPGP or PIV subset, SSH `sk-*` key, or TOTP vault.
- [ ] RDP settings, signed firmware updates, storage encryption discussion.
- [ ] Side-channel and fault-injection notes from experiments.

**Exit:** a write-up of what changed and why.

## Suggested pacing

Phases 0-2 are foundations (can be slow). Phase 3 is the first big payoff.
Phases 4-7 are optional depth. If you get stuck, write the blocker down in an
ADR or issue rather than silently working around it.
