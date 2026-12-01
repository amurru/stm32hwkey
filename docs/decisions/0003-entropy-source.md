# ADR 0003: Avalanche-diode entropy with software conditioning

- **Status:** Accepted (education only)
- **Date:** 2026-11-30

## Context

STM32F407 has no hardware RNG. Every key application needs unpredictable bits.
The user wants to learn by building a physical entropy source from a
reverse-biased diode fed into a pin, combined with software randomness.

## Decision

Build a reverse-biased junction noise circuit, square it up with a comparator
(or sample with the ADC), run health tests on the raw bits, condition them with
a hash, and seed a DRBG in software. All key generation draws from the DRBG.

## Consequences

- Positive: teaches the full entropy pipeline and why raw noise is not enough.
- Negative: the source is unvalidated, environment-sensitive, and vulnerable to
  physical interference. It may not work reliably at 3.3 V with common diodes.
- We must implement health tests and refuse to generate keys when they fail.
- A test-only fixed-seed mode is permitted for deterministic testing, clearly
  labeled and never mixed with real key generation.
- Upgrade path: add an external secure element (ATECC608/SE050) and move key
  storage there, documented as a later phase.
