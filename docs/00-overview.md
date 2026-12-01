# Project overview

This project is a hands-on study of hardware security keys. The idea is to build
several different "key" applications on one cheap development board so you can
see which parts are shared (entropy, key storage, USB transport, crypto) and
which parts are protocol-specific.

## What a hardware security key actually provides

A hardware key is a small computer that holds secret material and exposes a
narrow, well-defined interface to a host computer. The host never sees the
private key. Instead, the host sends a challenge or a hash, and the device
returns a signature or a yes/no answer. Ideally the device also requires a
physical user gesture (button press) or a PIN, so malware on the host cannot
use the key silently.

The interesting engineering problem is not the crypto math itself, but the
system around it:

1. **Entropy:** where do the secret bits come from?
2. **Storage:** how are they kept across reboots, and how are they protected?
3. **Isolation:** what can a compromised host or a physical attacker reach?
4. **Protocol:** how does the host talk to the device in a standard way?

## The key types in this project

### 1. Software access key (FIDO2/WebAuthn dongle)

This is a standards-based authenticator. The host (browser or OS) sends a
WebAuthn `makeCredential` or `getAssertion` request. The device creates or uses
a private key and returns an ECDSA P-256 signature. Because the protocol is
standard, it works with real websites without a custom driver. This is our
first milestone because it is the most complete "product-like" example and it
forces us to implement CBOR, COSE, USB HID, user presence, and key storage.

### 2. Detached signing key

A simpler custom protocol: host sends the SHA-256 hash of a file, the device
asks for a button press, signs the hash, and returns the signature plus the
public key. The host verifies with a normal crypto library. This teaches the
essentials of signing without the WebAuthn protocol overhead. We will prefer
Ed25519 here because its nonce handling is deterministic and less fragile than
hand-rolled ECDSA nonces.

### 3. Crypto asset cold wallet

The device derives addresses from a seed using BIP39/BIP32 and signs
transaction data using secp256k1. Strictly testnet or regtest: no real funds.
This is the most complex application because of address encodings, derivation
paths, and transaction/PSBT parsing. The educational goal is to understand
how a signing device keeps keys offline while the host builds transactions.

### 4. Other key types to explore later

- OpenPGP card (Gnuk is a famous STM32-based reference implementation).
- PIV (the protocol used by many government/enterprise smart cards).
- SSH security keys (`sk-ssh-ed25519@openssh.com`).
- TOTP/HOTP secret vault with a display.
- A code-signing root of trust for firmware updates.

## Recommended learning order

Follow `docs/04-roadmap.md`. The short version:

1. Blinky and serial on the actual board.
2. Entropy source and health tests, long before any key is generated.
3. Shared crypto and CBOR, tested on the host with known vectors.
4. Minimal FIDO2 registration/authentication.
5. FIDO2 extras (PIN, resident keys).
6. Signing key.
7. Cold wallet.
8. Hardening and the extra key types.

## What is intentionally out of scope

- Real funds, real accounts, production deployments.
- Certified randomness (NIST SP 800-90B validation, AIS31, etc.).
- Secure-element or tamper-resistant packaging (we discuss the upgrade path).
- NFC (USB is enough for the first milestones).

## Project log

`docs/10-journey.md` is the chronological engineering log. It records what was
tried, what failed, the evidence that identified each root cause, and the
verification that closed each milestone. The numbered docs explain how the
system works; the journey explains how we got there and is the source material
for a later write-up.
