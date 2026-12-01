# Hardware notes: DollaTek STM32F407VET6

> Verify every pin on your actual PCB. "STM32F407VET6" names the MCU, not a
> universal board layout. At least three different boards are sold under this
> name, with different LEDs, buttons, USB connectors and flash chip-select pins.
>
> **This project's board: STM32_F4VE Ver 3.6** (silkscreen `STM32F4VE` /
> `STM32_F4VE Ver:36 SN:2021Z`), black PCB with microSD, RTC battery and
> "DevEBox" / "New-TFT" markings. Use the F4VE pin map below: LEDs PA6/PA7,
> buttons PA0/PE4/PE3, W25Q16 chip select PB0. The boot jumper is BT0 on the J3
> side header, not the unidentified multi-pin header.

## The MCU

STM32F407VET6:

- ARM Cortex-M4F at up to 168 MHz with single-precision FPU.
- **512 KB flash**, **192 KB SRAM** (128 KB regular SRAM plus 64 KB CCM), LQFP100.
- 8 MHz HSE and 32.768 kHz LSE crystals on the common boards.
- USB OTG FS on PA11 (D-) and PA12 (D+), several SPI/I2C/USART, SDIO, CAN, ADC.
- Rust target: `thumbv7em-none-eabihf`.
- The 8 MHz HSE crystal is present on the schematic, but its startup is
  unverified on the Ver 3.6 board. Phase 0 runs from HSI until it is tested.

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

## Which board do you have?

The DollaTek listings match two different documented designs, and the part name
is identical for both. Identify your PCB before trusting any LED or button pin.

| Feature | STM32 F4VE V2.0 / MCUDev Black | DevEBox STM32F4XX-M | Waveshare Core407V |
|---------|-------------------------------|---------------------|--------------------|
| Size | about 62 x 85 mm (some revisions 72 x 85 mm) | about 41 x 69 mm | core board, all IO on headers |
| Side headers | 2 x 24 pins | 2 x 22 pins | 2.54 mm IO expander, all MCU pins |
| User LEDs | PA6, PA7 (active low) | PA1 (active low) | **none**, only power LED |
| User buttons | PA0 (active high), PE4, PE3 (active low) | PA0 (active high) | **none**, only reset |
| W25Q16 chip select | PB0 | PA15 | depends on carrier board |
| USB connector | Mini-B | Micro-B | Mini-B |
| Debug header | 10 x 2 JTAG/SWD | 5-pin SWD | JTAG/SWD |
| Notes | 5V header tied to VBUS; extra D+ pull-up R21 can violate USB spec | 5V header tied to VBUS | needs external button and LED for this project |

### Identification steps

1. Read the silkscreen on the PCB (for example `STM32_F4VE V2.0` or
   `DevEBox STM32F4XX_M`).
2. Measure the board. About 62 x 85 mm points to F4VE; about 41 x 69 mm points to
   DevEBox; a bare core board with no user button points to Core407V.
3. Count the side-header pins: 24 per side is F4VE, 22 per side is DevEBox.
4. Press the reset button and look for a user LED. No user LED or user button
   means you have a core board and must add them externally.

Record the result in `firmware/boards/dollatek-f407vet6/README.md`.

## Verified chip-level signals

| Interface | MCU signals | Notes |
|-----------|-------------|-------|
| SWD | PA13 = SWDIO, PA14 = SWCLK, NRST | Keep SWD enabled while debugging |
| USB OTG FS | PA11 = D-, PA12 = D+ | Needs an accurate 48 MHz USB clock from the 8 MHz HSE |
| USART1 console | PA9 = TX, PA10 = RX | 3.3 V logic |
| SDIO | PC8-PC11 data, PC12 clock, PD2 command | microSD is 3.3 V |
| SPI1 (W25Q16) | PB3 SCK, PB4 MISO, PB5 MOSI | CS is PB0 on F4VE, PA15 on DevEBox |
| I2C1 (future secure element) | PB8 = SCL, PB9 = SDA | Free on the common boards |
| Entropy analog input | PC0 = ADC123_IN10 | Broken out on all variants, not used by onboard LEDs |
| Entropy digital input | PE0 | Optional comparator output instead of ADC sampling |

## Pin budget for this project

- USB HID for FIDO2: PA11/PA12.
- SWD: PA13/PA14/NRST.
- User presence: the board button if it has one, otherwise an external button
  from PE2/PE3 to GND with a pull-up.
- Status: the board LED if it has one, otherwise an external LED on PE1.
- Entropy: PC0 as ADC input (preferred) or PE0 as a digital comparator input.
- Console: PA9/PA10 over a USB-serial adapter, or USB CDC ACM once USB works.

## Power and safety

- The F4VE and DevEBox boards tie the +5V header rail directly to USB VBUS.
  **Never power the board from USB and an external 5 V supply at the same time.**
- Some F4VE revisions add an external D+ pull-up (R21). If USB enumeration is
  unreliable, inspect that resistor against the schematic before changing code.
- GPIO is 3.3 V. Do not feed 5 V into a non-5V-tolerant pin or an analog input.
- Disconnect power before rewiring the entropy circuit.

## What we still need from you

1. Confirm the board variant (marking, size, header count, LED/button presence).
2. Confirm the debug probe model and how it is wired (SWDIO, SWCLK, GND, NRST, 3.3 V sense).
3. Decide whether the user-presence button and status LED are onboard or external.
4. Gather the entropy circuit parts (see `hardware/README.md`).
5. Confirm the host OS is Linux and whether you want udev rules for HID access.

## Entropy circuit at a glance

A reverse-biased junction produces avalanche noise. We amplify or compare it,
sample it with the ADC or a GPIO, then condition the raw bits in software. Full
details are in `docs/05-entropy-design.md`; circuit notes belong in
`hardware/README.md`.

## Sources

- STM32-base F4VE V2.0: https://stm32-base.org/boards/STM32F407VET6-STM32-F4VE-V2.0.html
- STM32-base DevEBox STM32F4XX-M: https://stm32-base.org/boards/STM32F407VET6-STM32F4XX-M.html
- MCUDev Black F407VE notes: https://github.com/mcauser/BLACK_F407VE
- MCUDev DevEBox F407VET6 notes: https://github.com/mcauser/MCUDEV_DEVEBOX_F407VET6
- Waveshare Core407V: https://www.waveshare.com/wiki/Core407V
- Board comparison and clock notes: https://esp32.co.uk/stm32f407vet6-development-board-pinout-hardware-guide-2026/
