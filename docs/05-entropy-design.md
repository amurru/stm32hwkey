# Entropy design: avalanche diode plus software conditioning

This is the most important document in the project. Every key ultimately comes
from the bits produced here, so we treat this subsystem as the security
foundation.

## Why we need an external circuit

The STM32F407 has no RNG peripheral. Unlike the F417/F427, there is no
hardware-generated random bit stream we can read from a register. Software PRNGs
(such as a PRNG seeded with a constant) are deterministic and useless for key
generation. We therefore need a physical entropy source.

## Physical source: reverse-biased junction noise

A reverse-biased PN junction operated near avalanche breakdown produces
electrical noise. This is a classic DIY true-random-source technique. Practical
notes:

- A common silicon small-signal diode such as a 1N4148 typically breaks down at
  tens of volts, so **3.3 V is usually not enough** to put it into avalanche.
- A reverse-biased base-emitter junction of a small BJT breaks down around 5-7 V,
  and low-voltage Zeners exist below that. Many DIY designs use a 5 V supply and
  a current-limiting resistor with such a junction.
- You must limit the current with a resistor. Do not connect a junction directly
  across a supply.
- The noise signal is small (often millivolts or less). Do **not** feed it
  directly into a digital GPIO and assume the input threshold will make clean
  decisions. GPIO thresholds are imprecise, slow edges can cause metastability,
  and temperature/voltage drift will bias the result.
- Preferred approach: amplify with an op-amp or feed a comparator such as an
  LM393 with hysteresis, then sample the clean digital output into a GPIO, or
  sample the analog noise with the ADC and threshold it in software.
- Keep the circuit away from noisy digital lines, and add decoupling.

A conceptual block diagram (values are starting points, not a verified design):

```text
5 V (or local boost) --[ current limit R ]--+--- reverse-biased junction --- GND
                                            |
                                            +---[ amplifier / comparator ]---> MCU GPIO
```

Document the actual circuit and measured values in `hardware/README.md`.

## Where it connects on this board

- Preferred: amplified noise into **PC0** (`ADC123_IN10`), sampled with the ADC
  and thresholded in software.
- Alternative: comparator output into **PE0**, sampled as a digital input.
- Both pins are free on the documented F4VE, DevEBox and Core407V boards.
- Avoid PA6/PA7 (LEDs on F4VE), PA1 (LED on DevEBox), PB0 or PA15 (W25Q16 chip
  select), PB3/PB4/PB5 (SPI flash), and PA13/PA14 (SWD).

## Sampling and raw bits

- Sample at a modest, fixed rate (for example tens of kHz). Record raw bits.
- The raw bit stream is **not** a key and must never be used directly.
- Collect long raw streams on the host during development and inspect them with
  `tools/entropy/capture_and_screen.py`.

## Health tests (before using any bit)

We do not need certification for a learning project, but we do need to notice a
dead or stuck source. Implement at least:

1. **Repetition count test:** count consecutive identical bits. A simple
   conservative cutoff for roughly 1 bit/sample and false-positive rate
   `alpha = 2^-20` is `C = 1 + ceil(-log2(alpha)/H)`, about 21 for `H = 1`.
   A run at or above the cutoff means the source failed; stop and report.
2. **Adaptive proportion test:** within a window (commonly 64 samples), check
   whether ones or zeros occur too often. Use the cutoff tables in NIST
   SP 800-90B rather than guessing numbers.
3. **Basic frequency check:** over a larger block, the proportion of ones should
   be near 0.5. This catches gross bias.

If any health test fails: do not generate keys, do not seed the DRBG from that
block, and surface a clear error over the console.

## Conditioning and DRBG

Health tests only detect obvious failure; they do not guarantee full entropy.
Condition the raw bits before use:

1. Accumulate a block of raw bits (for example 256 bits).
2. Hash them with SHA-256 (or use a Hash_DRBG style derivation) to produce a
   conditioned block. Never claim more output entropy than the conservative
   estimate of the input.
3. Seed a DRBG (HMAC-DRBG per NIST SP 800-90A is a reasonable study target) once
   at boot from conditioned blocks.
4. Reseed periodically from fresh conditioned entropy.
5. All application randomness (nonces, key generation, credential IDs) comes
   from the DRBG, never from raw samples directly.

For deterministic testing, allow a **clearly marked test-only** mode where the
DRBG is seeded from a fixed vector. Never let that mode ship in a real key, and
label any keys created in that mode as `DEV`.

## Validation workflow

1. Print raw bits over the console while the host captures them.
2. Run `tools/entropy/capture_and_screen.py` and the simpler checks above.
3. Optionally run a statistical battery (dieharder/PractRand) on a large capture.
4. Repeat at different temperatures/supply voltages if you can; note the drift.
5. Only then start Phase 2, where the first test keys are generated.

## What this does not give us

This is a hobby-grade entropy source. It has no certification, no tamper
protection, and no guarantee against a nearby attacker influencing the circuit.
It exists to teach the pipeline: physical noise, health tests, conditioning,
DRBG, and key generation. The upgrade path for a real device is a certified
secure element (for example an ATECC608 or SE050) that provides both TRNG and
protected key storage. Document that difference in the threat model.

## Safety while experimenting

- Respect voltage limits: never exceed the MCU pin ratings; buffer the signal
  through a comparator before the GPIO.
- Use a current-limiting resistor and check that nothing overheats.
- Use a supply you can disconnect easily during the first experiments.
