# ADR 0005: Crypto library selection

- **Status:** Proposed (verify crate versions when online)
- **Date:** 2026-11-30

## Context

We need SHA-256, HMAC, ECDSA P-256, Ed25519, secp256k1, CBOR/COSE, and a DRBG,
all `no_std` and reasonably constant-time.

## Decision (proposed)

Prefer RustCrypto crates (`sha2`, `hmac`, `p256`, `k256`, `digest`, `signature`,
`elliptic-curve`), `ed25519-dalek` for Ed25519 with the `subtle` crate for
constant-time comparisons, and a `no_std`-capable CBOR crate. Evaluate
`ctap-types` or similar for CTAP2/CBOR structures before writing custom parsers.

## Consequences

- Must confirm which versions compile for `thumbv7em-none-eabihf` and what
  features enable `no_std`.
- If a crate is too heavy, implement the minimal primitive locally and record a
  separate ADR: hand-written crypto is a last resort for a security project.
- Crypto code must have host-side vector tests regardless of crate choice.
