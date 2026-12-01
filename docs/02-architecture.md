# Architecture

## Layering

The goal is that each key application reuses the same foundation:

```text
+----------------------+   +----------------------+   +----------------------+
|  fido2-key (CTAP2)   |   |   signing-key        |   |   cold-wallet        |
+----------------------+   +----------------------+   +----------------------+
|                    common: protocol helpers, UI, confirmation state        |
+----------------------------------------------------------------------------+
|           crypto: hashes, HMAC, ECDSA P-256, Ed25519, secp256k1, DRBG       |
+----------------------------------------------------------------------------+
|     storage: flash key slots, wear leveling, monotonic counters             |
+----------------------------------------------------------------------------+
|     entropy: diode sampling, health tests, whitening, DRBG seeding          |
+----------------------------------------------------------------------------+
|     transport: USB HID (FIDO2), USB CDC ACM or custom HID (host CLI)         |
+----------------------------------------------------------------------------+
|     board support: pins, clocks, buttons, LEDs (per-board config)           |
+----------------------------------------------------------------------------+
```

In the Rust workspace this maps to:

- `firmware/common`: everything shared, `no_std`.
- `firmware/fido2-key`: the binary for the first milestone.
- `firmware/signing-key`, `firmware/cold-wallet`: future binaries.
- `firmware/boards/dollatek-f407vet6`: board-specific constants and setup.

## Trust boundaries

1. **Host to device:** untrusted. Every request is parsed defensively; malformed
   CBOR or oversized buffers must not crash or leak memory.
2. **Device to user:** the button press (and later a PIN) is the authorization
   channel. It must be impossible for the host to fake.
3. **Physical attacker:** out of scope for protection, but always in scope for
   documentation. We assume flash can be dumped.

## Key material and storage

We will separate three kinds of secrets:

- **Device attestation key (FIDO2):** one per device, created at provisioning
  time, used to sign attestation statements. For learning, prefer `none` or
  self attestation first, then add a packed attestation key later.
- **Credential private keys (FIDO2):** one per relying party. Non-resident
  credentials are encrypted and stored on the host inside the credential ID;
  resident keys live in device flash. Start with non-resident, then add resident.
- **Application seeds (signing, wallet):** derived from the conditioned entropy
  source and stored in flash slots.

Storage sketch:

```text
flash region (separate from firmware)
  +-- header: magic, version, slot count, CRC
  +-- slot 0: key blob (encrypted/authenticated if a KEK is added later)
  +-- slot 1: ...
  +-- metadata: PIN hash, counters, flags
```

For phase 1 we will keep it simpler: a fixed number of slots, a CRC, and a
documented "no confidentiality against physical attacker" limitation. Do not
overbuild encryption before the protocols work.

## Entropy and DRBG

The diode gives us raw bits of unknown quality. The pipeline is:

```text
avalanche diode -> comparator/GPIO -> raw bit stream
    -> health tests (does it look alive and non-constant?)
    -> conditioning (hash-based whitening, e.g. SHA-256 of accumulated bits)
    -> DRBG seed (HMAC-DRBG or similar, seeded once at boot)
    -> all randomness used by applications
```

Details and caveats are in `docs/05-entropy-design.md`. The important rule:
**never let a key be generated from raw, unconditioned samples.**

## USB interfaces

- **FIDO2 HID:** USB HID usage page `0xF1D0`, usage `0x01`, 64-byte reports.
  This is what browsers, `libfido2` and operating systems expect. The current
  firmware implements the CTAPHID transport (INIT, PING, WINK, CBOR) and answers
  CTAP2 `authenticatorGetInfo`.
- **Debug console:** USB CDC ACM (`cafe:4001`) on `/dev/ttyACM0`, enabled by the
  `cdc-console` cargo feature (default). It is a composite device: the FIDO HID
  interface coexists with the console. Disable the feature with
  `--no-default-features --features board-f4ve,clock-hse` for a HID-only build.
- **Host CLI / signing / wallet:** USB CDC ACM (virtual serial) for a simple
  framed text or binary protocol. It is easier to debug than a custom HID class
  and does not need special drivers on Linux/macOS.
- Unless there is a good reason, do not expose a mass-storage or DFU interface
  that can overwrite firmware without authentication. Firmware update security
  is a later phase.

## Boot and update story

Phase 0 flashes through the STM32 ROM DFU bootloader over USB, with the USART1
ROM bootloader as a fallback. SWD works once a probe is available. A later phase
can add a signed update mechanism. Without it, anyone with USB or SWD access can
replace the firmware and steal keys, which is acceptable for a learning device
but worth writing down.

## Debug transport

- **UART console:** USART1 on PA9/PA10, 115200 8N1. This is the primary diagnostic
  path while there is no probe. See `docs/09-console.md`.
- **RTT:** `defmt` over SWD, once a probe exists. Do not make it a hard
  dependency for bring-up.
- Keep both behind a debug feature or debug build. Release firmware for a
  security key should not print diagnostics or key material.
