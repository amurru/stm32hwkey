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
| HSE | 8 MHz (schematic; verify the Y2 marking) |
| LSE | 32.768 kHz |
| Backup | CR1220 battery holder / VBAT |
| Target | `thumbv7em-none-eabihf` |

## Board features

| Feature | Pin / connector | Notes |
|---------|-----------------|-------|
| User LEDs | PA6 (D1), PA7 (D3) | Active low (sinking) |
| User buttons | PA0 (WK_UP), PE4 (K0), PE3 (K1) | PA0 active high; PE4/PE3 active low |
| USB | PA11 (D-), PA12 (D+) | Mini-B connector J4 |
| SWD | PA13 (SWDIO), PA14 (SWCLK) | 2x10 JTAG header P1 on the V2.0 schematic |
| USART1 | PA9 (TX), PA10 (RX) | 4-pin ISP_COM header J6 on the V2.0 schematic |
| W25Q16 flash | CS PB0, SCK PB3, MISO PB4, MOSI PB5 | 2 MiB external SPI flash, U3 |
| microSD | SDIO PC8-PC12, PD2 | 4-bit SDIO, U5 |
| Side headers | J2 and J3, 2 x 24 pins | Main expansion headers |
| TFT header | J1 | 2x16 female on the V2.0 schematic, not used |
| Boot pins | J3 pins 1-4 = 3V3, pin 5 = BT0, pin 6 = BT1, pins 7-10 = GND | BT0 is BOOT0, BT1 is PB2/BOOT1 |

The reverse-engineered stm32-base table lists J3 pin 6 as PE2. That is a typo:
the schematic net is `PB2/BOOT1`, and the same page says the BOOT1 jumper is
connected to PB2.

The 18-pin header on this Ver 3.6 board is not documented in the V2.0 schematic
we have. It is labelled SWD/USART1 but does not match the V2.0 2x10 JTAG header
P1 or the 4-pin serial header J6. It is **not needed** for flashing or for the
console. The `New-TFT` marking suggests it may be a display header. Do not assume
its pin order.

## Unverified on this revision

| Item | Why it matters | How to check |
|------|----------------|--------------|
| HSE frequency | USB needs 48 MHz from the PLL; DFU proves HSE oscillates but not its value | Read the Y2 marking, then UART boot log with a timeout |
| PLL and 48 MHz clock | The 168 MHz / HSE build hung before the LED loop | Retry with a timeout, an HSI fallback and a boot log |
| 18-pin SWD/USART1 header | Could be a second debug/serial port or a display connector | Leave alone until a Ver 3.6 schematic appears |
| R21 D+ pull-up | Can violate USB spec and break enumeration | Inspect or measure D+ to 3V3 |
| Full J2/J3 pinout | Only LEDs PA6/PA7 and boot pins are proven on hardware | The V2.0 schematic and stm32-base tables are the best source; verify before wiring |

The LED pins, the boot jumper and the DFU path are confirmed on hardware. Other
pin assignments come from the V2.0 schematic, which matches the Ver 3.6 board for
everything observed so far.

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
- USB needs a correct 48 MHz clock from HSE. USB DFU works, and the F407 ROM
  bootloader derives its USB clock from HSE, which indicates the crystal
  oscillates. The previous 168 MHz build still hung before the LED loop, so
  check the Y2 marking (it may be 25 MHz, not 8 MHz) before trusting the PLL
  values. Phase 0 stays on HSI until then. Once HSE is confirmed at 8 MHz, the
  intended PLL is PLLM=4, PLLN=168, PLLP=2, PLLQ=7: 8 / 4 * 168 / 2 = 168 MHz
  SYSCLK and 8 / 4 * 168 / 7 = 48 MHz USB. If Y2 turns out to be 25 MHz, the
  equivalent is PLLM=25, PLLN=336, PLLP=2, PLLQ=7.
- Do not put USB or SDIO DMA buffers in CCM RAM.

## Probe and flashing

Observed on 2026-12-01:

- USB enumeration with the factory firmware: `0483:5720 mcudev USB Card Reader`,
  full speed. The microSD reader and USB connection work.
- `probe-rs list`: no debug probe found.
- DFU flashing works through BT0 and `dfu-util`.
- LEDs D1 (PA6) and D3 (PA7) blink with the default HSI clock.
- The first build used the 8 MHz HSE and a 168 MHz PLL; it hung before the LED
  loop. DFU success indicates HSE oscillates, so the likely causes are a wrong HSE
  frequency value (check Y2) or a PLL setup problem. Add a timeout and a UART log
  before retrying.

### DFU over USB (no probe needed)

Use the BT0 pin on the J3 side header:

1. Find the 2x24 side header that begins with four 3V3 pins (this is J3).
2. The next pins are **BT0** (pin 5), **BT1** (pin 6), then four GND pins.
3. Fit a 2-pin jumper across **J3 pins 3-5** (3V3 to BT0). This is the intended
   jumper position; pins 3 and 5 are in the same column. A wire from BT0 to any
   3V3 pin also works.
4. Reset or replug USB.
5. Confirm the bootloader:

   ```bash
   lsusb | grep 0483
   ```

   It should show `0483:df11`.
6. From the repository root, run `./tools/flash-dfu.sh`.
7. Remove the jumper and reset. LEDs D1 (PA6) and D3 (PA7) blink.

`dfu-util` notes:

- `Invalid DFU suffix signature` is expected for a raw `.bin` and is harmless.
- The first status can be `dfuERROR ... firmware is corrupt`. This means the ROM
  bootloader has no runtime DFU application to return to, not that the flash is
  broken. `dfu-util` clears the status and continues.
- If the board is still in DFU after flashing, BOOT0 is still high. Remove the
  jumper and press reset.

If the silkscreen or the 3V3 block is unclear, use a 1 kOhm resistor between 3V3
and the candidate BT0 pin first, and measure before making a direct connection.

Boot mode table:

| BOOT0 (J3 pin 5) | BOOT1 (J3 pin 6) | Mode |
|------------------|------------------|------|
| 0 | x | user flash |
| 1 | 0 | system memory (USB DFU, USART1 ISP) |
| 1 | 1 | internal SRAM |

R7 and R8 pull both boot pins low when no jumpers are fitted.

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
1 = 5V  (VBUS, leave open)
2 = GND
3 = RX  (PA10, board input)
4 = TX  (PA9, board output)
```

Use 3.3 V logic, cross TX/RX with the adapter (adapter TX to pin 3, adapter RX
to pin 4), and connect a common ground. Do not connect the adapter VCC pin while
the board is powered over USB.

Both FTDI (`0403:...`) and Silicon Labs CP210x (`10c4:ea60`) adapters work.
Identification, loopback tests, permissions, host tools and troubleshooting are
in `docs/09-console.md`.

### Serial bootloader fallback

The same J6 header can flash the board through the STM32 ROM bootloader:

1. BOOT0 high (J3 pins 3-5), BOOT1 low (no jumper on 4-6).
2. Reset.
3. `stm32flash -b 57600 -m 8e1 -w app.bin -v -g 0x0 /dev/ttyUSB0`

USART1 in the ROM bootloader is 8 data bits, even parity, 1 stop bit, and it
auto-bauds after the first `0x7F` byte. `stm32flash` defaults to 57600 8E1,
which is a safe rate. The port prints nothing in a plain terminal; that is
normal.
