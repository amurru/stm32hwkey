# Detached signing key (planned, Phase 5)

Application: accept a 32-byte hash over USB CDC ACM, require a button press,
sign with Ed25519, return signature and public key for host verification.

Not implemented yet. It will be added to the workspace as its own binary once
`hwkey-common` provides crypto, storage, transport and UI. See
`docs/06-protocols.md` for the proposed frame format.
