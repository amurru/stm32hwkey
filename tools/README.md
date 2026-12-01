# Development tools

Small helpers for provisioning, capturing and validating data from the board.

- `entropy/`: raw entropy capture and screening. See `entropy/capture_and_screen.py`.
- `flash-dfu.sh`: convert the ELF to a binary and flash it through the STM32 ROM
  DFU bootloader. Enter DFU with BT0 to 3V3, reset, then run the script.

Any tool that handles key material must print clear `DEV` / test-only labels and
never write real secrets to disk unencrypted.
