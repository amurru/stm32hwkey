# Board config: STM32_F4VE Ver 3.6 (DollaTek / DevEBox)

Confirmed from the back silkscreen:

- `STM32F4VE`
- `STM32_F4VE Ver:36 SN:2021Z`
- `DevEBox`
- `New-TFT`

This is the larger **F4VE** layout, not the compact DevEBox STM32F4XX-M. Use the
`board-f4ve` cargo feature, which is the default.

## MCU facts

| Item | Value |
|------|-------|
| Part | STM32F407VET6 (LQFP100) |
| Core | Cortex-M4F, up to 168 MHz |
| Flash | 512 KB |
| SRAM | 192 KB total: 128 KB at `0x20000000`, 64 KB CCM at `0x10000000` |
| HSE | 8 MHz |
| LSE | 32.768 kHz |
| Backup | CR1220 battery holder / VBAT |
| Target | `thumbv7em-none-eabihf` |

## Board features

| Feature | Pin / connector | Notes |
|---------|-----------------|-------|
| User LEDs | PA6 (D1), PA7 (D3) | Active low (sinking) |
| User buttons | PA0 (WK_UP), PE4 (K0), PE3 (K1) | PA0 active high; PE4/PE3 active low |
| USB | PA11 (D-), PA12 (D+) | Mini-B connector |
| SWD | PA13 (SWDIO), PA14 (SWCLK) | 2x10 JTAG header on the V2.0 schematic |
| USART1 | PA9 (TX), PA10 (RX) | 4-pin ISP_COM header on the V2.0 schematic |
| W25Q16 flash | CS PB0, SCK PB3, MISO PB4, MOSI PB5 | 2 MiB external SPI flash |
| microSD | SDIO PC8-PC12, PD2 | 4-bit SDIO |
| Side headers | J2 and J3, 2 x 24 pins | Main expansion headers |
| Boot pins | J3 pins 1-4 = 3V3, pin 5 = BT0, pin 6 = BT1, pins 7-10 = GND | BT0 is BOOT0 |

The 18-pin header on this Ver 3.6 board is not documented in the V2.0 schematic
we have. It is **not needed** for flashing this project. The `New-TFT` marking
suggests it may be the display header. Do not assume its pin order.

## Project pin assignment

| Function | Pin | Notes |
|----------|-----|-------|
| USB D- / D+ | PA11 / PA12 | OTG FS device |
| SWDIO / SWCLK | PA13 / PA14 | Keep debug enabled |
| Reset | NRST | JTAG header |
| Console TX / RX | PA9 / PA10 | USART1, or USB CDC ACM later |
| Entropy analog | PC0 | ADC123_IN10, free on this board |
| Entropy digital (optional) | PE0 | Comparator output instead of ADC |
| User presence | PA0 | WK_UP button, active high |
| Status LED | PA6 | D1, active low |
| Future secure element | PB8 / PB9 | I2C1 SCL / SDA |
| W25Q16 chip select | PB0 | Avoid using as GPIO |

## Power and clock notes

- The +5V header rail is tied directly to USB VBUS. Do not power from USB and an
  external 5 V supply at the same time.
- Some F4VE revisions fit an extra D+ pull-up (R21), which can break USB
  enumeration. Check the schematic if USB misbehaves.
- USB needs a correct 48 MHz clock from the 8 MHz HSE. Phase 0 deliberately runs
  from the internal HSI clock because Embassy's HSE startup loop has no timeout;
  if the crystal does not start, the board hangs before the LED loop. Once HSE is
  verified, the intended PLL is PLLM=4, PLLN=168, PLLP=2, PLLQ=7:
  8 / 4 * 168 / 2 = 168 MHz SYSCLK and 8 / 4 * 168 / 7 = 48 MHz USB.
- Do not put USB or SDIO DMA buffers in CCM RAM.

## Probe and flashing

Observed on 2026-12-01:

- USB enumeration with the factory firmware: `0483:5720 mcudev USB Card Reader`,
  full speed. The microSD reader and USB connection work.
- `probe-rs list`: no debug probe found.
- DFU flashing works through BT0 and `dfu-util`.
- LEDs D1 (PA6) and D3 (PA7) blink with the default HSI clock.
- The first build used the 8 MHz HSE and a 168 MHz PLL; it hung before the LED
  loop. Treat HSE startup as unverified on this revision until it is tested with
  a timeout or a UART log.

### DFU over USB (no probe needed)

Use the BT0 pin on the J3 side header:

1. Find the 2x24 side header that begins with four 3V3 pins.
2. The next pins are **BT0** (pin 5), **BT1** (pin 6), then four GND pins.
3. Jumper BT0 to any 3V3 pin (pins 1-4).
4. Reset or replug USB.
5. Confirm the bootloader:

   ```bash
   lsusb | grep 0483
   ```

   It should show `0483:df11`.
6. From the repository root, run `./tools/flash-dfu.sh`.
7. Remove the BT0 jumper and reset. LED D1 (PA6) should blink.

If the silkscreen or the 3V3 block is unclear, use a 1 kOhm resistor between 3V3
and the candidate BT0 pin first, and measure before making a direct connection.

### SWD

The V2.0 schematic shows a 2x10 JTAG header. With a probe connected there:

```text
probe-rs run --chip STM32F407VE --protocol swd
```

The 18-pin header labeled SWD/USART1 on this revision is not required for this
project and its pinout is not documented in the schematic we have.

### Serial console

The V2.0 schematic shows a 4-pin `ISP_COM` header J6:

```text
1 = 5V
2 = GND
3 = RX (PA10)
4 = TX (PA9)
```

Use 3.3 V logic and cross TX/RX with the FTDI adapter. Do not connect the FTDI 5V
pin while the board is powered over USB.
