# Testing strategy

## Principles

- Test crypto and parsers on the host first, with published vectors. Firmware
  debugging is much slower than `cargo test`.
- Keep test-only seed injection behind a compile-time feature and a visible
  `DEV` label. It must never mix with real key generation.
- Every phase has a demonstrable end-to-end check before the next phase starts.

## Phase 0: board bring-up

Confirmed checks on the STM32_F4VE Ver 3.6:

- Board identified from silkscreen: `STM32_F4VE Ver:36`, LEDs PA6/PA7, buttons
  PA0/PE4/PE3.
- Correct `board-*` feature selected (`board-f4ve` is the default).
- All board variants build for `thumbv7em-none-eabihf`.
- ROM DFU path works: BOOT0 high, `0483:df11` enumerates, `tools/flash-dfu.sh`
  writes the image, BOOT0 low, application runs.
- LED blink timing observed on D1 (PA6) and D3 (PA7); both toggle once per
  second in the Phase 0 build.
- The HSE build runs at 168 MHz SYSCLK from the 8.000 MHz crystal; the LEDs
  blink at the same rate as the HSI build.
- USB CDC ACM enumerates as `cafe:4001` and exposes `/dev/ttyACM0`.
- A byte written to `/dev/ttyACM0` is echoed back, which validates the 48 MHz
  USB clock and the USB data path.

Still to check:

- Optional: USB-serial adapter loopback before it touches the board.
- Optional: USART1 console as a USB debugging fallback.
- Optional: HSE timeout and HSI fallback if the crystal ever fails to start.
- Optional: SWD connect, flash and reset via `probe-rs`, plus RTT logs.
- Optional: `stm32flash` over USART1 as a DFU backup.

Do not require RTT for Phase 0. DFU plus a UART console is enough, and it is the
only path available without a probe.

## Phase 1: entropy

- Capture raw bits over serial for at least a few minutes.
- Run `python3 tools/entropy/capture_and_screen.py < capture.txt`.
- Check longest run, frequency, and (once implemented) adaptive proportion.
- Deterministic DRBG vector test on the host (fixed seed, known output).
- Fail-path test: force the health tests to fail and verify no key is generated.

## Phase 2: crypto and storage

- SHA-256 and HMAC-SHA-256 against NIST vectors.
- ECDSA P-256 sign/verify against known vectors (RFC/NIST or the crypto crate's
  own test data).
- CBOR round-trip tests, including malformed/truncated input.
- Flash slots: write/read/CRC, power-cycle simulation, wear-level counter check.

## Phase 3-4: FIDO2

Tools:

- `python-fido2` (`Fido2Client`) for scripted registration and authentication.
- `libfido2` tools: `fido2-token -I`, `fido2-cred -M`, `fido2-cred -V`.
- A real browser with a throwaway account on `webauthn.io` or similar.
- Optional: Chrome DevTools virtual authenticator for comparing behavior.
- USB analyzer or `usbmon` if descriptor/HID issues appear.

Checks:

- GetInfo returns expected versions and algorithms.
- Registration produces a credential the host can verify.
- Authentication requires a physical button press; without it, it times out.
- Two relying parties get different credentials.
- Malformed CBOR returns an error, not a crash.
- Reboot: non-resident credentials still authenticate (key reconstructed from
  the credential ID); resident keys survive if enabled.

## Phase 5: signing key

- Hash a known file on the host; sign; verify with an independent Ed25519
  implementation.
- Confirm that skipping the button press produces no signature.
- Corrupt a frame (CRC) and confirm rejection.
- Compare two signatures over the same hash: Ed25519 should be deterministic.

## Phase 6: cold wallet

- BIP39/BIP32 known test vectors (seed -> extended keys -> address).
- Address shown on device matches host derivation for a testnet path.
- Sign a fixed testnet transaction hash; verify signature and pubkey on host.
- Broadcast to regtest/testnet and confirm acceptance.
- Check that every screen/LED confirmation mentions `DEV` and testnet.

## Hardware-in-the-loop notes

Keep a checklist in `tests/README.md` for each phase: board revision, probe,
USB cable, power supply, firmware hash, and timestamp. It makes failures
reproducible when the same bug appears weeks later.

## Fuzzing ideas (later)

- Feed random CBOR frames to the HID endpoint and watch for panics.
- Vary report fragmentation boundaries.
- Send oversized payloads and truncated frames.
