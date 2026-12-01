#!/usr/bin/env python3
"""Educational smoke test for raw entropy bits.

Reads stdin, extracts '0' and '1' characters (whitespace and other text are
ignored), and reports simple statistics. The repetition-count cutoff below is a
conservative teaching value for roughly 1 bit/sample; it is NOT a NIST SP 800-90B
certification. Use this to catch a dead or stuck source, not to prove security.

Example:
    python3 tools/entropy/capture_and_screen.py < capture.txt
"""

from __future__ import annotations

import sys

# Simplified RCT cutoff: C = 1 + ceil(-log2(2^-20) / 1) = 21.
REPETITION_CUTOFF = 21
# Heuristic only; a real adaptive proportion test uses SP 800-90B tables.
FREQUENCY_TOLERANCE = 0.05
MIN_BITS = 64


def main() -> int:
    text = sys.stdin.read()
    bits = [int(ch) for ch in text if ch in "01"]

    if len(bits) < MIN_BITS:
        print(
            f"Need at least {MIN_BITS} bits on stdin (got {len(bits)}).",
            file=sys.stderr,
        )
        return 2

    n = len(bits)
    ones = sum(bits)
    ratio = ones / n

    longest = 1
    run = 1
    previous = bits[0]
    for bit in bits[1:]:
        run = run + 1 if bit == previous else 1
        previous = bit
        if run > longest:
            longest = run

    print(f"bits:           {n}")
    print(f"ones:           {ones} ({ratio:.4%})")
    print(f"zeros:          {n - ones} ({1 - ratio:.4%})")
    print(f"longest run:    {longest}")

    ok = True
    if abs(ratio - 0.5) > FREQUENCY_TOLERANCE:
        print("WARN: frequency is far from 0.5; possible bias")
        ok = False
    if longest >= REPETITION_CUTOFF:
        print(f"WARN: repetition count reached cutoff {REPETITION_CUTOFF}")
        ok = False

    print("SCREEN: PASS" if ok else "SCREEN: FAIL")
    print("Reminder: screening is not certification. See docs/05-entropy-design.md")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
