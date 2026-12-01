# Hardware notes: STM32_F4VE Ver 3.6

> "STM32F407VET6" names the MCU, not a universal board layout. Several boards are
> sold under that name with different LEDs, buttons, USB connectors and flash
> chip-select pins. Verify pins against your actual PCB before trusting a table.
>
> **This project's board: STM32_F4VE Ver 3.6** (silkscreen `STM32F4VE` /
> `STM32_F4VE Ver:36 SN:2021Z`, `DevEBox`, `New-TFT`). Black PCB, microSD slot,
> RTC battery holder. Use the F4VE column everywhere below.

The board was identified on 2026-12-01. Phase 0 blinks LEDs D1 (PA6) and D3
(PA7) over the ROM DFU bootloader, so the LED pins and the flashing path are
confirmed in practice. Everything else in this document is from the schematic
and from reverse-engineered board notes; items that are still unverified are
listed at the end.

## The MCU

STM32F407VET6:

- ARM Cortex-M4F at up to 168 MHz with single-precision FPU.
- **512 KB flash**, **192 KB SRAM** (128 KB regular SRAM plus 64 KB CCM), LQFP100.
- 8 MHz HSE and 32.768 kHz LSE crystals on the F4VE schematic.
- USB OTG FS on PA11 (D-) and PA12 (D+), several SPI/I2C/USART, SDIO, CAN, ADC.
- Rust target: `thumbv7em-none-eabihf`.
- The 8 MHz HSE crystal is on the schematic. USB DFU works, and the F407 ROM
  bootloader derives the USB clock from HSE, which indicates the crystal is
  alive. Its exact frequency is still unverified: the bootloader accepts any HSE
  from 4 to 26 MHz. Phase 0 runs from HSI until the Y2 marking is read and the
  PLL is retried.

### Important limitations of the F407 family

- **No hardware RNG.** The F415/F417/F427/F429 add an RNG (and some add a crypto
  accelerator). The F407 does not. All randomness comes from the external
  avalanche-diode circuit in `docs/05-entropy-design.md`.
- **No AES/SHA hardware accelerator.** All crypto runs in software on the M4.
- **No secure element, no secure boot, no tamper detection.** Debug access is
  enabled by default. RDP Level 2 permanently disables debug, so do not set it
  casually.
- **CCM RAM is not DMA-accessible.** Do not place USB, SDIO or SPI DMA buffers
  at `0x10000000`.

## Confirmed board features

| Feature | Pin / connector | Notes |
|---------|-----------------|-------|
| User LED D1 | PA6 | active low (sinking); confirmed by blink test |
| User LED D3 | PA7 | active low (sinking); confirmed by blink test |
| Power LED D0 | +3.3 V rail | always on while powered |
| Button WK_UP | PA0 | active high |
| Button K0 | PE4 | active low |
| Button K1 | PE3 | active low |
| Reset | NRST | tactile button |
| USB | PA11 (D-), PA12 (D+) | Mini-B connector J4; VBUS tied to the 5 V rail |
| SWD/JTAG | PA13 (SWDIO), PA14 (SWCLK), PB3 (SWO), PB4 (TRST), NRST | 2x10 header P1 |
| USART1 console | PA9 (TX), PA10 (RX) | 4-pin J6 `ISP_COM` header |
| W25Q16 flash | CS PB0, CLK PB3, DO PB4, DI PB5 | 2 MiB SPI NOR flash, U3 |
| microSD | PC8-PC12, PD2 | 4-bit SDIO, U5 |
| Side headers | J2 and J3, 2 x 24 pins | main expansion headers |
| Boot selection | J3 pins 1-10 | 3V3, BT0, BT1, GND; see below |
| TFT LCD header | J1 | 2x16 female on the V2.0 schematic; not used here |

### Boot selection on J3

The first ten pins of J3 form the boot jumper block:

| J3 pin | Signal | Notes |
|--------|--------|-------|
| 1, 2 | +3.3 V | |
| 3, 4 | +3.3 V | same columns as pins 5 and 6 |
| 5 | BT0 / BOOT0 | jumper to pin 3 sets BOOT0 = 1 |
| 6 | BT1 / PB2 (BOOT1) | jumper to pin 4 sets BOOT1 = 1 |
| 7, 8, 9, 10 | GND | |

- A 2-pin jumper across **J3 pins 3-5** sets BOOT0 high.
- A 2-pin jumper across **J3 pins 4-6** sets BOOT1 high.
- No jumpers means both boot pins are pulled low by R7/R8 and the board boots
  from user flash.
- R23 and R33 (510 Ohm) sit in the boot jumper network and limit current if the
  wrong jumper is fitted. They are not a substitute for checking the schematic
  before wiring something new.

Boot modes:

| BOOT0 | BOOT1 | Mode |
|-------|-------|------|
| 0 | x | user flash (normal application) |
| 1 | 0 | system memory: ROM USB DFU and USART1 ISP |
| 1 | 1 | internal SRAM |

The reverse-engineered board table on stm32-base lists J3 pin 6 as `PE2`. That
is a typo in the table: the schematic net is `PB2/BOOT1`, and the same page says
"BOOT1 jumper connected to PB2". Use PB2.

### J6 serial header

| J6 pin | Signal | Notes |
|--------|--------|-------|
| 1 | +5V | tied directly to USB VBUS; do not feed power here while USB is connected |
| 2 | GND | common ground with the adapter |
| 3 | PA10 / USART1_RX | connect adapter TX here |
| 4 | PA9 / USART1_TX | connect adapter RX here |

Wiring, adapter identification, loopback tests, permissions and the USART1 ROM
bootloader are covered in `docs/09-console.md`.

### P1 JTAG/SWD header

2x10 IDC header from the V2.0 schematic:

| Pin | Signal | Pin | Signal |
|-----|--------|-----|--------|
| 1 | +3.3 V | 2 | +3.3 V |
| 3 | TRST / PB4 | 4 | GND |
| 5 | TDI / PA15 | 6 | GND |
| 7 | TMS / SWDIO / PA13 | 8 | GND |
| 9 | TCK / SWCLK / PA14 | 10 | GND |
| 11 | RTCK / NC | 12 | GND |
| 13 | TDO / SWO / PB3 | 14 | GND |
| 15 | NRST | 16 | GND |
| 17 | NC | 18 | GND |
| 19 | NC | 20 | GND |

An ST-Link or CMSIS-DAP on P1 gives SWD and RTT logs. No probe is available yet.

### USB DFU

Observed behavior on this board:

- Factory firmware enumerated as `0483:5720 mcudev USB Card Reader`.
- With BOOT0 high the ROM bootloader enumerates as `0483:df11`.
- `dfu-util` flashes at `0x08000000`; the Phase 0 image is about 75 KB.
- The `Invalid DFU suffix signature` warning is harmless for a raw `.bin`.
- The initial `dfuERROR ... firmware is corrupt` status is normal when the
  bootloader has no runtime DFU application. `dfu-util` clears it and proceeds.

### The 18-pin header

This revision has an 18-pin header labelled with SWD/USART1 that does not exist
on the V2.0 schematic (which has a 2x10 JTAG header P1, a 4-pin serial header J6
and a 2x16 TFT header J1). The `New-TFT` marking suggests a display connector,
but the pinout is undocumented. Treat it as unknown and do not connect anything
to it. It is not needed for flashing, SWD or the serial console.

## Board variants (for reference)

The part name is identical across several layouts. This table is here so a
future board can be identified quickly; the project's own board is the F4VE.

| Feature | STM32 F4VE V2.0 / Ver 3.6 | DevEBox STM32F4XX-M | Waveshare Core407V |
|---------|---------------------------|---------------------|--------------------|
| Size | about 62 x 85 mm | about 41 x 69 mm | core board, all IO on headers |
| Side headers | 2 x 24 pins | 2 x 22 pins | 2.54 mm IO expander, all MCU pins |
| User LEDs | PA6, PA7 (active low) | PA1 (active low) | **none**, only power LED |
| User buttons | PA0 (active high), PE4, PE3 (active low) | PA0 (active high) | **none**, only reset |
| W25Q16 chip select | PB0 | PA15 | depends on carrier board |
| USB connector | Mini-B | Micro-B | Mini-B |
| Debug header | 2 x 10 JTAG/SWD | 5-pin SWD | JTAG/SWD |
| Notes | 5 V header tied to VBUS; extra D+ pull-up R21 can violate USB spec | 5 V header tied to VBUS | needs external button and LED for this project |

### Side-header pin map (F4VE)

J2:

| Pin | Signal | Pin | Signal | Pin | Signal | Pin | Signal |
|-----|--------|-----|--------|-----|--------|-----|--------|
| 1 | 5V | 2 | 5V | 3 | 5V | 4 | 5V |
| 5 | 3V3 | 6 | 3V3 | 7 | 3V3 | 8 | 3V3 |
| 9 | GND | 10 | GND | 11 | PE2 | 12 | PE3 |
| 13 | PE4 | 14 | PE5 | 15 | PE6 | 16 | PC13 |
| 17 | PC0 | 18 | PC1 | 19 | PC2 | 20 | PC3 |
| 21 | VREF- | 22 | VREF+ | 23 | PA0 | 24 | PA1 |
| 25 | PA2 | 26 | PA3 | 27 | PA4 | 28 | PA5 |
| 29 | PA6 | 30 | PA7 | 31 | PC4 | 32 | PC5 |
| 33 | PB0 | 34 | PB1 | 35 | PE7 | 36 | PE8 |
| 37 | PE9 | 38 | PE10 | 39 | PE11 | 40 | PE12 |
| 41 | PE13 | 42 | PE14 | 43 | PE15 | 44 | PB10 |
| 45 | PB11 | 46 | PB12 | 47 | PB13 | 48 | PB14 |

J3:

| Pin | Signal | Pin | Signal | Pin | Signal | Pin | Signal |
|-----|--------|-----|--------|-----|--------|-----|--------|
| 1 | 3V3 | 2 | 3V3 | 3 | 3V3 | 4 | 3V3 |
| 5 | BT0 | 6 | BT1 (PB2) | 7 | GND | 8 | GND |
| 9 | GND | 10 | GND | 11 | PE1 | 12 | PE0 |
| 13 | PB9 | 14 | PB8 | 15 | PB7 | 16 | PB6 |
| 17 | PB5 | 18 | PB3 | 19 | PD7 | 20 | PD6 |
| 21 | PD5 | 22 | PD4 | 23 | PD3 | 24 | PD2 |
| 25 | PD1 | 26 | PD0 | 27 | PC12 | 28 | PC11 |
| 29 | PC10 | 30 | PA15 | 31 | PA12 | 32 | PA11 |
| 33 | PA10 | 34 | PA9 | 35 | PA8 | 36 | PC9 |
| 37 | PC8 | 38 | PC7 | 39 | PC6 | 40 | PD15 |
| 41 | PD14 | 42 | PD13 | 43 | PD12 | 44 | PD11 |
| 45 | PD10 | 46 | PD9 | 47 | PD8 | 48 | PB15 |

## Verified chip-level signals

| Interface | MCU signals | Notes |
|-----------|-------------|-------|
| SWD | PA13 = SWDIO, PA14 = SWCLK, NRST | Keep SWD enabled while debugging |
| USB OTG FS | PA11 = D-, PA12 = D+ | Needs an accurate 48 MHz USB clock from HSE (8 MHz assumed) |
| USART1 console | PA9 = TX, PA10 = RX | 3.3 V logic |
| SDIO | PC8-PC11 data, PC12 clock, PD2 command | microSD is 3.3 V |
| SPI1 (W25Q16) | PB3 SCK, PB4 MISO, PB5 MOSI | CS is PB0 on F4VE, PA15 on DevEBox |
| I2C1 (future secure element) | PB8 = SCL, PB9 = SDA | Free on this board |
| Entropy analog input | PC0 = ADC123_IN10 | J2 pin 17, not used by onboard LEDs |
| Entropy digital input | PE0 | J3 pin 12, optional comparator output |

## Pin budget for this project

| Function | Pin | Conflict check |
|----------|-----|----------------|
| USB HID for FIDO2 | PA11/PA12 | dedicated USB pins |
| SWD | PA13/PA14/NRST | keep free for debugging |
| User presence | PA0, PE4, PE3 | onboard buttons, active high / active low |
| Status LEDs | PA6, PA7 | onboard D1/D3, active low |
| Entropy | PC0 (ADC) or PE0 (GPIO) | both free on this board |
| Console | PA9/PA10 | J6 header, or USB CDC ACM once USB works |
| External SPI flash | PB0 CS, PB3/PB4/PB5 SPI | PB3/PB4 are also JTAG pins; keep debug in SWD mode |
| Future secure element | PB8/PB9 I2C1 | free |

## Power and safety

- The F4VE ties the +5 V header rail directly to USB VBUS. **Never power the
  board from USB and an external 5 V supply at the same time.**
- Some F4VE revisions add an external D+ pull-up (R21). If USB enumeration is
  unreliable, inspect that resistor against the schematic before changing code.
- GPIO is 3.3 V. Do not feed 5 V into a non-5V-tolerant pin or an analog input.
- The serial adapter's VCC pin must stay unconnected while the board is powered
  over USB.
- Disconnect power before rewiring the entropy circuit or the serial header.

## Open questions and verification TODOs

1. **HSE frequency.** USB DFU indicates the crystal oscillates, but not its
   exact frequency: the F407 ROM bootloader accepts 4 to 26 MHz. Read the marking
   on Y2. If it is `25.000` instead of `8.000`, the 8 MHz PLL values are wrong and
   explain the hang; the 25 MHz equivalent is PLLM=25, PLLN=336, PLLP=2,
   PLLQ=7. Then add a timeout and a console log, and retry the PLL.
2. **FTDI or CP210x adapter.** Identify the chip, the pin order and the logic
   level. See `docs/09-console.md`.
3. **18-pin header.** Unidentified. Leave it alone unless a schematic for Ver 3.6
   appears.
4. **USB connector type.** The V2.0 schematic says Mini-B. Confirm on the board
   before buying a spare cable.
5. **R21 D+ pull-up.** Check whether it is fitted; it can affect USB enumeration
   later.

## Entropy circuit at a glance

A reverse-biased junction produces avalanche noise. We amplify or compare it,
sample it with the ADC or a GPIO, then condition the raw bits in software. Full
details are in `docs/05-entropy-design.md`; circuit notes belong in
`hardware/README.md`.

## Sources

- STM32-base F4VE V2.0 (pin tables, warnings, schematic):
  https://stm32-base.org/boards/STM32F407VET6-STM32-F4VE-V2.0.html
- Original F4VE V2.0 schematic (Altium PDF):
  https://stm32-base.org/assets/pdf/boards/original-schematic-STM32F407VET6-STM32_F4VE_V2.0.pdf
- Working F4VE LED example (LED2 = PA6, LED3 = PA7, CubeMX pin map):
  https://github.com/surpriserom/STM32F4VE_LED-blinker
- STM32-base DevEBox STM32F4XX-M:
  https://stm32-base.org/boards/STM32F407VET6-STM32F4XX-M.html
- MCUDev Black F407VE notes: https://github.com/mcauser/BLACK_F407VE
- MCUDev DevEBox F407VET6 notes: https://github.com/mcauser/MCUDEV_DEVEBOX_F407VET6
- Waveshare Core407V: https://www.waveshare.com/wiki/Core407V
- ST AN2606 bootloader application note:
  https://www.st.com/resource/en/application_note/an2606-introduction-to-system-memory-boot-mode-on-stm32-mcus-stmicroelectronics.pdf
