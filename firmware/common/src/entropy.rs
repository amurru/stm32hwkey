//! Physical entropy pipeline (Phase 1).
//!
//! Planned: raw-bit acquisition from the board's diode circuit, health tests
//! (repetition count, adaptive proportion, frequency), hash-based whitening,
//! and a DRBG that seeds all key generation.
//!
//! Critical rule: raw samples are never keys. See `docs/05-entropy-design.md`.
