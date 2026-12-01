# ADR 0004: FIDO2/WebAuthn as the first end-to-end milestone

- **Status:** Accepted
- **Date:** 2026-11-30

## Context

We want a first key type that is both educational and demonstrably useful. A
custom dongle is easier, but a standards-based authenticator proves that the
whole stack (USB, CBOR, COSE, crypto, user presence, key storage) works with
real software.

## Decision

Implement a minimal CTAP2 authenticator over USB HID first:
`authenticatorGetInfo`, `authenticatorMakeCredential`, and
`authenticatorGetAssertion`, with non-resident keys and `none`/self attestation.
Add PIN, resident keys and attestation keys in a later phase.

## Consequences

- The signing key and cold wallet can reuse the crypto/storage foundation.
- Early versions will not support full FIDO2 features; that is acceptable and
  documented.
- Testing requires standard host tools and a throwaway web account.
