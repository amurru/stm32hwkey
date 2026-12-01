# Hardware notes

Circuit design notes for the entropy source and the board interface. Keep the
verified pin table in `firmware/boards/dollatek-f407vet6/README.md`.

## Avalanche noise source (see docs/05-entropy-design.md)

Conceptual chain:

```text
supply -- current-limiting resistor -- reverse-biased junction -- GND
                    |
                    +-- amplifier/comparator -- MCU GPIO (or ADC input)
```

## Parts to gather

- Small-signal BJT (2N3904 / BC547) or a low-voltage Zener for the reverse-biased
  junction. A common 1N4148 usually needs tens of volts, so it is a poor choice
  for a 3.3 V or 5 V board.
- Current-limiting resistor (start around 10 kOhm and calculate for your supply).
- Op-amp or comparator (for example LM393) with passives for gain and hysteresis.
- Decoupling capacitors and a clean 5 V supply with a common ground.
- Breadboard, jumpers, and a series resistor to protect the ADC/GPIO input.
- Optional: small shielded enclosure or ground plane to reduce pickup.

## Where it connects

- Preferred: amplified noise into PC0 (`ADC123_IN10`), sampled by the ADC.
- Alternative: comparator output into PE0, sampled as a digital input.
- Avoid pins already used by LEDs, buttons, USB, SWD and the W25Q16 flash.

Things to decide and record here as you experiment:

- Junction type and measured breakdown behavior. A 1N4148 usually needs tens of
  volts, so 3.3 V may be insufficient; a BJT base-emitter junction or a
  low-voltage Zener with a 5 V supply is a common alternative.
- Supply voltage and current-limiting resistor value. Never exceed pin ratings.
- Amplifier/comparator part, gain, and hysteresis.
- Sampling method: ADC threshold in software, or comparator output into a GPIO.
- Measured raw bit rate, observed bias, and longest-run results from the
  screening tool.
- How the circuit is physically protected from touch and nearby noisy lines.

## Connector checklist

- SWD: SWDIO, SWCLK, NRST, GND, VCC (3.3 V) on P1, a 2x10 IDC header.
- USB device port: Mini-B J4, PA11/PA12, VBUS, GND.
- Serial console: J6 `ISP_COM`, 3.3 V TTL, 115200 8N1. See `docs/09-console.md`.
- User button and status LED: onboard on the F4VE.
- Entropy input pin and its return ground.
- Any spare header pins for a future display or secure element.

## Serial console header

```text
J6 ISP_COM
1  +5V (VBUS)  leave open
2  GND         adapter GND
3  PA10 RX     adapter TX
4  PA9  TX     adapter RX
```

The adapter's VCC pin stays unconnected while the board is USB-powered. Use
3.3 V logic and a common ground. FTDI (vendor `0403`) and CP210x (`10c4:ea60`)
adapters are both covered in `docs/09-console.md`, including identification,
loopback tests and the USART1 ROM bootloader fallback.

## Safety

Use a current-limited supply, keep the probe connected while probing the
circuit, and disconnect power before rewiring. This circuit is for learning and
is not a certified random source.
