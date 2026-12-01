# Development tools

Small helpers for provisioning, capturing and validating data from the board.

- `entropy/`: raw entropy capture and screening. See `entropy/capture_and_screen.py`.
- `flash-dfu.sh`: convert the ELF to a binary and flash it through the STM32 ROM
  DFU bootloader. Enter DFU with BT0 to 3V3, reset, then run the script.

## flash-dfu.sh

```bash
# default: debug build of fido2-key
./tools/flash-dfu.sh

# explicit ELF, for example a release build
./tools/flash-dfu.sh firmware/target/thumbv7em-none-eabihf/release/fido2-key
```

Details:

- Converts the ELF with `llvm-objcopy -O binary` and refuses images larger than
  512 KB.
- Flashes at `0x08000000` with `dfu-util -d 0483:df11 -a 0 -s 0x08000000:leave`.
- The `Invalid DFU suffix signature` warning is expected for a raw binary and is
  harmless.
- The first status report can be `dfuERROR ... firmware is corrupt`. This is
  normal when the ROM bootloader has no runtime application; `dfu-util` clears
  the status and continues.
- If the board stays in DFU after flashing, BOOT0 is still high. Remove the
  jumper and press reset.

Flashing and console steps are in `docs/01-hardware.md` and `docs/09-console.md`.

Any tool that handles key material must print clear `DEV` / test-only labels and
never write real secrets to disk unencrypted.
