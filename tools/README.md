# Development tools

Small helpers for provisioning, capturing and validating data from the board.

- `entropy/`: raw entropy capture and screening. See `entropy/capture_and_screen.py`.
- `fido2-hid-probe.py`: test the CTAP HID transport directly through
  `/dev/hidrawN` (INIT, PING, getInfo), without libfido2.
- `flash-dfu.sh`: convert the ELF to a binary and flash it through the STM32 ROM
  DFU bootloader. Enter DFU with BT0 to 3V3, reset, then run the script.

## fido2-hid-probe.py

```bash
fido2-token -L                       # find the hidraw node
python3 tools/fido2-hid-probe.py /dev/hidraw0
```

It prints the channel ID and capability flags from `CTAPHID_INIT`, echoes a
ping, and sends a CTAP2 `authenticatorGetInfo` request. The GetInfo body is
printed as hex; the first byte is the CTAP2 status (`0x00` is success). This is
useful when `fido2-token` is unavailable or when the transport itself is
suspect. The node is normally root-only, so run it with `sudo` if needed.

On Linux the script prepends the report ID byte that hidraw expects on write
(`0x00`, because the device uses unnumbered reports). Without that byte, a
packet whose first byte is `0x00` is shifted by one and the device sees a
malformed report. libfido2 and python-fido2 do the same thing.

## flash-dfu.sh

```bash
# rebuild the default image, then flash it
./tools/flash-dfu.sh

# explicit ELF: skips the build and flashes exactly this file
./tools/flash-dfu.sh firmware/target/thumbv7em-none-eabihf/release/fido2-key

# HSI fallback: build it, then pass the ELF so the script does not rebuild
(cd firmware && cargo build -p fido2-key --no-default-features --features board-f4ve)
./tools/flash-dfu.sh firmware/target/thumbv7em-none-eabihf/debug/fido2-key
```

Details:

- With no argument, the script runs `cargo build -p fido2-key` first. This
  prevents flashing a stale ELF left behind by a different feature build, which
  has already caused confusion once.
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
