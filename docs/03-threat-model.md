# Threat model

This is an educational device. The purpose of this document is to be honest
about what the design does and does not protect, so that we do not accidentally
learn bad security habits.

## Assets

| Asset | Why it matters |
|-------|----------------|
| FIDO2 credential private keys | Allow impersonation of the user on web services |
| FIDO2 attestation key | Identifies "this device"; abuse enables fake authenticators |
| Signing key | Allows forging signatures attributed to the user |
| Wallet seed / secp256k1 keys | Direct control of testnet funds |
| PIN / user verification secret | Gates use of the keys |
| User presence state | Prevents silent use by malware |

## Adversaries and mitigations

| Adversary | Mitigation | Reality check |
|-----------|-----------|---------------|
| Malicious website / host | Standard FIDO2 origin binding; per-RP keys | Effective if the protocol is implemented correctly |
| Malware on the host | User-presence button; optional PIN | Effective only if the device enforces the gesture in hardware/firmware |
| Attacker who steals the board | No useful mitigation on a dev board | Flash can be read over SWD; keys are effectively exposed |
| Attacker with a debug probe | RDP can raise the bar | RDP Level 2 is irreversible and still not a secure element |
| Side-channel observer (power/EM) | Constant-time code where feasible | Software crypto on an M4 is leaky; this is a study topic, not a defense |
| Fault injection (glitching) | Checks on critical results | Out of scope for early phases |
| Bad entropy source | Health tests + conditioning + DRBG | Reduces risk but cannot create entropy that is not there |
| Malicious firmware update | Signed updates (later phase) | Until then, firmware replacement defeats all protections |

## Explicit limitations

1. **No true RNG on the MCU.** The diode circuit is homemade and unvalidated.
   It may be biased, temperature-dependent, or influenced by nearby electronics.
   We condition it and test it, but we cannot claim certification.
2. **No secure element.** There is no tamper-resistant storage, no protected
   key generation, and no anti-glitch circuitry.
3. **Physical access wins.** Anyone holding the board can read flash or replace
   firmware. This project teaches protocol security, not physical security.
4. **Software crypto is not constant-time by default.** RustCrypto and our own
   code need review; timing and power side channels are real.
5. **Test material only.** Use testnet/regtest, throwaway web accounts, and
   files whose signatures do not matter.

## Rules we will follow

- Generate keys only after the entropy health tests pass.
- Never reuse a development seed for anything real.
- Keep distinct keys per application and per relying party.
- Treat every host message as hostile input: bounded buffers, strict parsing.
- Document every shortcut in an ADR instead of silently accepting it.
