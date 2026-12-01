# ADR 0001: Use Rust for firmware

- **Status:** Accepted
- **Date:** 2026-11-30

## Context

The firmware handles secret keys, untrusted USB input, and cryptographic code.
C is the language most STM32 reference projects use, but it makes memory-safety
bug classes (buffer overruns, use-after-free) easy to introduce. We want an
educational project that teaches good security habits.

## Decision

Use Rust with an embedded HAL from the `embassy` ecosystem and RustCrypto
libraries. Target `thumbv7em-none-eabihf`. Keep `no_std`. Use `probe-rs` and
`defmt` for flashing and logging.

## Consequences

- Positive: memory safety, strong typing for protocol structures, good crate
  ecosystem for P-256, secp256k1, Ed25519, SHA-2 and CBOR.
- Negative: fewer ready-made FIDO2/wallet firmware examples to copy than in C;
  some APIs and crate versions must be verified against current docs.
- We will read C reference implementations (Solo, Gnuk, Trezor) for protocol
  insight instead of forking their code.
