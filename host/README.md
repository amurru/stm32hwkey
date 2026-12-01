# Host-side tools

Utilities that talk to the board over USB. None exist yet; this directory
documents what will be added.

## Planned

- `fido2_test.py`: register and authenticate with a throwaway account using
  `python-fido2`, plus a dump of GetInfo. Used in Phases 3-4.
- `signing_cli.py`: hash a file, send the digest to the signing key, receive and
  verify the signature with an independent library. Phase 5.
- `wallet_cli.py`: derive testnet addresses and build/sign transactions. Phase 6.
- `entropy_capture.py`: capture raw bits from the console for screening (see
  `tools/entropy/capture_and_screen.py` for the actual screening step). Phase 1.

## Conventions

- Host tools live in Python for quick iteration; they are not security-critical.
- Independent verification is the rule: never verify a device signature with
  the same library the device used.
- Keep a `requirements.txt` with pinned versions once tools are implemented.
