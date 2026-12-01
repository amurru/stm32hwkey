# References

Links and search terms to consult. Verify current URLs and crate versions when
you go online. Crate versions in this repository were checked against the
registry on 2026-11-30; the board facts were checked on 2026-12-01.

## Specifications

- FIDO Alliance specifications (CTAP 2.x, U2F, attestation formats):
  https://fidoalliance.org/specifications/
- W3C WebAuthn Level 2/3: https://www.w3.org/TR/webauthn-2/
- CBOR, RFC 8949: https://www.rfc-editor.org/rfc/rfc8949
- COSE, RFC 8152: https://www.rfc-editor.org/rfc/rfc8152
- NIST SP 800-90A (DRBG), SP 800-90B (entropy sources):
  https://csrc.nist.gov/publications
- BIP39, BIP32, BIP44, SLIP-0010 (Bitcoin improvement proposals):
  https://github.com/bitcoin/bips and https://github.com/satoshilabs/slips
- RFC 8032 (Ed25519): https://www.rfc-editor.org/rfc/rfc8032

## STM32 / embedded Rust

- Embassy project and book: https://embassy.dev and https://github.com/embassy-rs/embassy
- `embassy-stm32`: https://github.com/embassy-rs/embassy/tree/main/embassy-stm32
- `stm32f4xx-hal`: https://github.com/stm32-rs/stm32f4xx-hal
- STM32F407 reference manual RM0090 and datasheet (search on st.com).
- `probe-rs`: https://probe.rs and https://github.com/probe-rs/probe-rs
- defmt: https://github.com/knurling-rs/defmt

## Board-specific references (verified 2026-12-01)

- STM32-base F4VE V2.0 (pin tables, warnings, schematic):
  https://stm32-base.org/boards/STM32F407VET6-STM32-F4VE-V2.0.html
- Original F4VE V2.0 schematic PDF:
  https://stm32-base.org/assets/pdf/boards/original-schematic-STM32F407VET6-STM32_F4VE_V2.0.pdf
- Working F4VE LED/CubeMX example: https://github.com/surpriserom/STM32F4VE_LED-blinker
- STM32-base DevEBox STM32F4XX-M (compact board, LED PA1):
  https://stm32-base.org/boards/STM32F407VET6-STM32F4XX-M.html
- MCUDev Black F407VE board notes and pin map:
  https://github.com/mcauser/BLACK_F407VE
- MCUDev DevEBox F407VET6 board notes and pin map:
  https://github.com/mcauser/MCUDEV_DEVEBOX_F407VET6
- Waveshare Core407V (core board, no user LED/button):
  https://www.waveshare.com/wiki/Core407V
- Board variant comparison, clock tree and USB notes:
  https://esp32.co.uk/stm32f407vet6-development-board-pinout-hardware-guide-2026/

## Clock, bootloader and serial references

- ST AN2606, system memory boot mode (DFU plus USART1 ISP, 8E1, auto-baud):
  https://www.st.com/resource/en/application_note/an2606-introduction-to-system-memory-boot-mode-on-stm32-mcus-stmicroelectronics.pdf
- STM32F407 reference manual RM0090 (RCC, USART, USB OTG FS):
  search on st.com, document RM0090.
- `stm32flash` (serial bootloader host tool):
  https://sourceforge.net/projects/stm32flash/
- FT232R datasheet, VCCIO and 3.3 V/5 V selection:
  https://www.ftdichip.com/Support/Documents/DataSheets/ICs/DS_FT232R.pdf
- Silicon Labs CP210x USB to UART bridges:
  https://www.silabs.com/interface/usb-bridges/classic/device.cp2102
- Embassy UART and USART examples:
  https://github.com/embassy-rs/embassy/tree/main/examples/stm32f4

## Crypto libraries to evaluate

- RustCrypto group (p256, k256, sha2, hmac, aes, elliptic-curve):
  https://github.com/RustCrypto
- `ed25519-dalek` and `curve25519-dalek`: https://github.com/dalek-cryptography
- `tiny-keccak`, `subtle` (constant-time helpers).
- C references worth reading even if we write Rust:
  micro-ecc https://github.com/kmackay/micro-ecc
  tinycrypt https://github.com/intel/tinycrypt

## Existing open-source devices (excellent study material)

- SoloKeys (FIDO2 on STM32, C firmware): https://github.com/solokeys/solo
- Gnuk (OpenPGP card on STM32): https://www.gnupg.org/software/gnuk/index.html
- Trezor firmware (STM32-based wallet): https://github.com/trezor/trezor-firmware
- Coldcard firmware (STM32 + secure element wallet): https://github.com/Coldcard/firmware
- Ledger firmware repositories: https://github.com/LedgerHQ

## Host tooling

- python-fido2: https://github.com/Yubico/python-fido2
- libfido2 tools: https://github.com/Yubico/libfido2
- WebAuthn demo: https://webauthn.io
- Bitcoin Core regtest/testnet docs: https://bitcoincore.org/en/doc/
