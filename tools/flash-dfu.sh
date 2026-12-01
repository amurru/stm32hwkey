#!/usr/bin/env bash
# Flash the firmware over the STM32 ROM DFU bootloader.
#
# Enter DFU first: fit a jumper across J3 pins 3-5 (3V3 to BT0), then reset or
# replug USB. The board should enumerate as 0483:df11. Afterwards remove the
# jumper and reset.
#
# With no argument, rebuild the default fido2-key image first. This prevents a
# stale or wrong-feature ELF from being flashed by accident. Pass an explicit
# ELF path to skip the build (for example a release or HSI-fallback build).
set -euo pipefail

cd "$(dirname "$0")/.."

if [[ $# -eq 0 ]]; then
	echo "Building the default fido2-key image..."
	(cd firmware && cargo build -p fido2-key)
fi

ELF="${1:-firmware/target/thumbv7em-none-eabihf/debug/fido2-key}"
BIN="${TMPDIR:-/tmp}/fido2-key.bin"

if [[ ! -f "$ELF" ]]; then
	echo "ELF not found: $ELF" >&2
	echo "Build it first: (cd firmware && cargo build -p fido2-key)" >&2
	exit 1
fi

llvm-objcopy -O binary "$ELF" "$BIN"
SIZE=$(stat -c %s "$BIN")

if ((SIZE > 524288)); then
	echo "Binary is ${SIZE} bytes, larger than the 512 KB flash." >&2
	exit 1
fi

echo "Flashing ${SIZE} bytes to 0x08000000 over DFU..."
dfu-util -d 0483:df11 -a 0 -s 0x08000000:leave -D "$BIN"
