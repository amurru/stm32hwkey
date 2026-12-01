# Protocol notes

Short orientation notes. Always consult the normative specifications linked in
`docs/08-references.md` when implementing; the summaries below are not normative.

## FIDO2 / WebAuthn (first milestone)

Two standards work together:

- **WebAuthn** is the browser/API side: a relying party asks the browser for a
  credential, the browser talks to an authenticator.
- **CTAP2** is the protocol between the browser/OS and the authenticator. Our
  device is a CTAP2 authenticator over USB HID.

USB HID details:

- Usage page `0xF1D0`, usage `0x01` (request) and `0x02` (response).
- 64-byte input and output reports. Longer CTAP2 messages are fragmented using
  the HID report header (sequence number plus continuation flag).

CTAPHID transport framing (64-byte reports):

```text
initialization:  CID(4) | 0x80|CMD | BCNT(2) | payload (57 max)
continuation:    CID(4) | SEQ(0..0x7f)   | payload (59 max)
```

- `CID` is the channel ID. The host allocates one with `CTAPHID_INIT` (0x06)
  on the broadcast channel `0xFFFFFFFF`; the response echoes the 8-byte nonce,
  returns the new CID, protocol version, device version and capability flags.
- `CMD` values: PING 0x01, MSG 0x03 (U2F), INIT 0x06, WINK 0x08, CBOR 0x10,
  KEEPALIVE 0x3B, ERROR 0x3F.
- Response command bytes also have bit 7 set, for example `0x90` for a CBOR
  response.
- A CTAP2 CBOR response is a **status byte followed by the CBOR map**
  (`0x00 || CBOR` on success). It is not a bare CBOR stream. Transport errors
  use `CTAPHID_ERROR`; CTAP2 command errors use a nonzero status byte.
- `BCNT` is the total payload length in bytes, so a message with `BCNT` larger
  than 57 needs continuation packets with sequence numbers starting at 0.

CTAP2 commands we will implement, in order:

- `authenticatorGetInfo` (0x04): capabilities, versions, algorithms.
- `authenticatorMakeCredential` (0x01): create a credential for a relying party.
- `authenticatorGetAssertion` (0x02): sign a client data hash for a credential.
- `authenticatorClientPIN` (0x06): PIN/user verification (later phase).
- Resident-key and credential-management commands (later phase).

CBOR is the encoding; COSE is used for public keys and signatures. For ES256:

- COSE algorithm identifier `-7` (ECDSA with SHA-256 over P-256).
- Credential keys are ECDSA P-256. Signing uses the client data hash supplied by
  the host, which binds the operation to the origin and challenge.

Attestation choices:

- `none` or self attestation first: easiest, no special manufacturing key.
- Packed attestation with a per-device key: later, after storage hardening.

Security properties to get right:

- Verify user presence (button) for every assertion; never let the host skip it.
- Keep one key per relying party; do not reuse a credential across sites.
- Reject malformed CBOR and oversized messages without panicking.
- Enforce timeouts so a held-down button cannot silently authorize many actions.

## Detached signing key

Custom, simple protocol over USB CDC ACM (virtual serial). Suggested frame:

```text
MAGIC | version | length | command | payload | CRC32
```

Commands: `GET_PUBKEY`, `SIGN_HASH`, `GET_INFO`, `WIPE` (with confirmation).

Design choices:

- The host sends a 32-byte SHA-256 digest, not the whole file. The host is
  responsible for hashing; the device signs the digest.
- Use Ed25519 (`EdDSA`, COSE alg `-8` if you use COSE). Deterministic nonces avoid
  the classic ECDSA nonce-reuse failure.
- Require a button press and report what is being signed (at minimum a short
  digest prefix on a display or LED pattern).
- Return signature and public key; verification must work with an independent
  host library (not our own code) to prove interoperability.

## Crypto cold wallet (testnet/regtest only)

Building blocks:

- BIP39 mnemonic seed, with the checksum verified on device.
- BIP32 hierarchical derivation on secp256k1 (`k256` crate family).
- BIP44/84/86 derivation paths; SLIP-0010 if ed25519-derived keys are needed.
- Address encoding (Base58Check for legacy, bech32 for segwit).
- PSBT parsing or, for the first version, signing a prepared transaction hash.

Start small: derive a public key/address for a known test vector, display it,
then sign a fixed digest. Only later add a minimal PSBT parser. Use regtest or
testnet exclusively, and label everything `DEV` in the UI.

## Other key types worth studying

- **OpenPGP card:** Gnuk is a well-known open-source implementation on STM32.
  Good for learning APDUs and the ISO 7816 smart-card framing.
- **PIV:** used in enterprise and government smart cards; APDU-based.
- **SSH security keys:** `sk-ssh-ed25519@openssh.com` builds on FIDO2-like
  authenticators; a natural extension once CTAP2 works.
- **TOTP/HOTP vault:** store secrets and display codes; teaches secret storage
  and time handling without a signature protocol.
- **Code-signing root:** use the device to sign firmware hashes; teaches
  firmware-update trust chains.

Do not start all of these at once. Pick one after Phase 6 and write an ADR first.
