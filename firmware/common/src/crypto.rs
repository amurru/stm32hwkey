//! Cryptographic primitives and protocol helpers (Phase 2).
//!
//! Planned: SHA-256, HMAC-SHA-256, ECDSA P-256, Ed25519, secp256k1 helpers,
//! constant-time comparisons, CBOR/COSE wrappers, and DRBG interfaces.
//!
//! All primitives must have host-side vector tests. Do not implement custom
//! crypto unless no suitable audited crate exists; see ADR 0005.
