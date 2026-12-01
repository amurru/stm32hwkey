# Engineering journey

This is the project log. The numbered documents in `docs/` are reference
material: pinouts, architecture, protocol notes, test plans. This file is the
story: what we tried, what broke, what the evidence was, and why we changed
direction. It is the raw material for a later blog post.

Keep it factual. Exact error strings and command output are more useful than a
tidy summary written after the fact.

## How to update this file

- Add one `## YYYY-MM-DD - Title` section per work session, below the previous
  entry. Do not rewrite old entries.
- Record the goal, the changes, the findings, the problems, the verification,
  and the next step.
- For every problem, write the symptom, the root cause, and the fix. If the root
  cause is still unknown, say so and describe the workaround.
- Keep the "Problems and fixes" table at the end in sync with new entries.
- Include the commands and outputs that convinced us something worked. That is
  the part that is hard to reconstruct later.
- If a later finding contradicts an earlier entry, add a correction note in the
  new entry instead of editing the old one.

## Timeline at a glance

| Date | Milestone | Result |
|------|-----------|--------|
| 2026-12-01 | Project scaffold, docs, board identification | Rust `no_std` workspace, ADRs, board is STM32_F4VE Ver 3.6 |
| 2026-12-01 | DFU flashing and blinky | ROM DFU via BT0 works, LEDs PA6/PA7 blink |
| 2026-12-01 | HSE clock | 8.000 MHz crystal confirmed, 168 MHz SYSCLK runs |
| 2026-12-01 | USB CDC ACM | `cafe:4001` enumerates, `/dev/ttyACM0` echoes |
| 2026-12-01 | FIDO2 HID and CTAP2 GetInfo | `fido2-token -I` reads the full info, raw probe passes |

## 2026-12-01 - Scope, docs and the board that was not what we thought

**Goal.** Pick a cheap STM32F407 board, set up a Rust `no_std` project, and get
one LED blinking without an SWD probe.

**What we built.** A Rust workspace under `firmware/` with a shared `common`
crate and the first application, `fido2-key`. Board selection is a cargo
feature (`board-f4ve`, `board-devebox`, `board-core407v`) so the same source can
run on the three common layouts. The documentation skeleton and five ADRs came
with it. Toolchain: `thumbv7em-none-eabihf`, embassy, `panic-probe`.

**Findings.**

- The physical board is an **STM32_F4VE Ver 3.6**, not the compact DevEBox
  layout. Silkscreen: `STM32_F4VE Ver:36`, `DevEBox`, `New-TFT`.
- LEDs are D1 on PA6 and D3 on PA7, both active low.
- Buttons are PA0 (active high) and PE4/PE3 (active low).
- USB is PA11/PA12, USART1 is PA9/PA10 on header J6 labelled `ISP_COM`.
- There is no on-board debugger. Flashing has to go through the STM32 ROM DFU
  bootloader, entered with BT0 on the J3 header.

**Problems.**

- **No LED after the first HSE build.** The suspicion was a bad HSE setup or a
  clock hang. The actual cause was much simpler: the image flashed was the
  `board-core407v` variant, whose LED is on PE1. The F4VE image uses PA6/PA7.
  With the correct board feature, the LEDs blinked.
- **Wrong conclusion for a while:** "HSE does not start" was really "wrong LED
  pin". The fix was to verify the board feature and the build artifact before
  debugging the clock tree.

**Verification.**

```text
lsusb in boot mode: 0483:df11 STMicroelectronics STM Device in DFU Mode
after flashing:     LEDs D1 (PA6) and D3 (PA7) blink
Y2 marking:         8.000 MHz
```

The 8 MHz HSE PLL was then run at 168 MHz SYSCLK (`PLLM=4, PLLN=168, PLLP=2,
PLLQ=7`) and the LEDs blinked at the expected rate.

**Lesson.** A no-LED result is not automatically a clock problem. Verify the
artifact first: board feature, LED pin, active level, and the strings inside the
ELF.

## 2026-12-01 - USB CDC, the 48 MHz proof, and the stale-build trap

**Goal.** Prove that the 48 MHz USB clock is real by enumerating a USB device,
not just by trusting the PLL configuration.

**What we built.** A USB CDC ACM console in the `clock-hse` build, with VID:PID
`cafe:4001` and product string `hwkey phase 0 CDC ACM`. The HSI fallback build
stayed LED-only, because USB cannot run without the 48 MHz clock.

**Findings.**

- The device enumerated as `cafe:4001` and exposed `/dev/ttyACM0`.
- Writing `hello-from-host` to the port echoed the same bytes back. That
  validates the clock tree, the OTG FS driver, the descriptor stack and the CDC
  data path in one test.
- A USB CDC device is a very cheap "my clock is right" indicator, much better
  than a blinking LED.

**Problems.**

- **The first USB flash appeared to do nothing.** The board kept blinking and
  no USB device appeared. The target ELF had been overwritten by the last build,
  which was the HSI fallback (`--no-default-features --features board-f4ve`).
  The flash script then wrote that stale ELF.
- **Fix.** `tools/flash-dfu.sh` now rebuilds the default image when it is called
  without an ELF argument. Passing an explicit ELF skips the build on purpose.
  Before flashing, check the artifact:

  ```bash
  strings firmware/target/thumbv7em-none-eabihf/debug/fido2-key | grep 'USB CDC'
  ```

- **One-off enumeration timeout.** After a DFU leave, the host once logged
  `device descriptor read/64, error -110`, then succeeded on a replug. It has
  not been root-caused; it may be a reset/settle timing issue between the ROM
  bootloader and the application.

**Verification.**

```text
lsusb:  cafe:4001 hwkey hwkey phase 0 CDC ACM
port:   /dev/ttyACM0
echo:   hello-from-host -> hello-from-host
```

**Lesson.** Cargo feature builds share one target directory. The last build wins.
Either rebuild the intended configuration last, or verify the ELF contents before
flashing. This mistake cost more time than any clock problem.

## 2026-12-01 - FIDO2 HID, GetInfo, and two protocol details

**Goal.** Replace the bring-up console with a real FIDO2 HID interface and
answer the first CTAP2 command, `authenticatorGetInfo`. GetInfo needs no keys,
no entropy and no user presence, so it is the safest way to exercise the
transport and the CBOR encoder.

**What we built.**

- A USB HID report descriptor for usage page `0xF1D0`, usage `0x01`, with
  64-byte input and output reports. This is the descriptor browsers and
  `libfido2` look for.
- CTAPHID framing in `src/hid.rs`: 4-byte channel ID, initialization packet with
  a 16-bit total length, continuation packets with sequence numbers, and
  fragment reassembly.
- CTAPHID commands INIT, PING, WINK and CBOR, plus transport error responses.
- A small canonical CBOR encoder in `src/cbor.rs`.
- `authenticatorGetInfo` in `src/ctap.rs`, returning versions, extensions,
  AAGUID, options, `maxMsgSize`, transports and an ES256 algorithm entry.
- A composite USB device: FIDO2 HID plus the CDC ACM console. The console is a
  cargo feature (`cdc-console`, default on) and can be dropped for a HID-only
  build.

**First hardware run.**

The device enumerated and the kernel created `/dev/hidraw0`:

```text
lsusb:  cafe:4001 hwkey hwkey FIDO2
kernel: hid-generic 0003:CAFE:4001.0001: hidraw0: USB HID v1.10 Device
fido2-token -L: /dev/hidraw0: vendor=0xcafe, product=0x4001 (hwkey hwkey FIDO2)
```

But `fido2-token -I` fell back to U2F:

```text
proto: 0x01
major: 0x00
minor: 0x01
build: 0x00
caps: 0x01 (wink, nocbor, msg)
```

**Problem 1: missing CTAP2 status byte.**

- **Symptom.** `fido2-token -I` reported `nocbor` and never parsed the GetInfo
  map. The raw INIT response actually had capabilities `0x05` (wink and CBOR).
  The debug trace showed the GetInfo response beginning with `0xa7`, the CBOR
  map byte, and a parse result of `167` (`0xa7`).
- **Root cause.** A CTAP2 CBOR response is not a bare CBOR stream. It is a
  status byte followed by the CBOR map: `0x00 || CBOR` on success. We sent only
  the map. `libfido2` read the first map byte as a nonzero status and forced a
  U2F fallback, which also cleared the CBOR capability bit. That is why the
  printed capabilities looked wrong even though the INIT response was correct.
- **Fix.** `ctap::handle` now writes the status byte first. On success the
  payload is `0x00 || CBOR`; on failure it is a single nonzero status byte.
- **Lesson.** When a host library reports a capability problem, check the
  response framing before changing the capability flags.

**Problem 2: hidraw writes need a report ID byte.**

- **Symptom.** The raw probe passed INIT, but PING and GetInfo timed out on
  channels such as `0x00001006`. The same packets worked on `0x42434445`.
- **Root cause.** On Linux, a write to `/dev/hidrawN` must include a leading
  report ID byte. This device uses unnumbered reports, so the byte is `0x00`.
  `libfido2` writes `report_out_len + 1` bytes for exactly this reason. The
  probe wrote 64 bytes, so any packet whose first byte was `0x00` (the high byte
  of the allocated channel ID) was shifted by one byte and the device saw a
  malformed report. A channel ID starting with `0x42` happened to hide the bug.
- **Fix.** `tools/fido2-hid-probe.py` now prepends `b"\x00"` on every write.
- **Lesson.** When a hand-written host probe disagrees with `libfido2`, compare
  the syscall-level bytes with the reference implementation. The protocol was
  fine; the host plumbing was not.

**Problem 3: one-off enumeration timeout.** After the reflash, the host logged
`device descriptor read/64, error -110` once, then enumerated on a replug. This
is the same behavior seen after the CDC flash. It is documented and not
currently blocking. If it becomes reproducible, the next suspects are the
post-DFU reset timing and the host controller retry behavior.

**Verification after the fixes.**

```text
$ fido2-token -I /dev/hidraw0
proto: 0x01
major: 0x00
minor: 0x01
build: 0x00
caps: 0x05 (wink, cbor, msg)
version strings: FIDO_2_0
transport strings: usb
algorithms: es256 (public-key)
aaguid: 68776b65792d6669646f322d30303031
options: nork, up, noplat
maxmsgsiz: 1024
```

```text
$ python3 tools/fido2-hid-probe.py /dev/hidraw0
INIT: channel=0x00001007 proto=1 version=0.1.0 caps=0x05 (wink, cbor)
PING: 'hwkey-ping' echoed
GETINFO: 83 bytes, status=0x00
a70181684649444f5f325f30...
```

The CDC console still echoed on `/dev/ttyACM0` with the HID interface active:

```text
hid-plus-cdc-ok -> hid-plus-cdc-ok
```

Committed as `86645b3 Add FIDO2 HID transport and CTAP2 GetInfo`.

**Lesson.** Two small framing mistakes produced confusing symptoms. The device
was doing most things right both times; the failures were at boundaries: the
CTAP2 status byte and the Linux hidraw report ID. Boundary bugs are where a
protocol log and a raw packet dump earn their keep.

## 2026-12-01 - Adding the engineering log

**Goal.** Keep a narrative record of the project for a later blog post, separate
from the reference documentation.

**Changes.** Added this file (`docs/10-journey.md`) and linked it from the README
and the docs overview. The format is session-based so future work appends an
entry instead of rewriting history. Added a repository `AGENTS.md` rule so future
sessions update the log as part of their normal workflow.

**Decision.** The numbered docs remain the source of truth for pinouts,
architecture, protocols and test plans. This file is the chronological story and
the "why". Both are needed: one is useful when working, the other is useful when
explaining.

## Problems and fixes

| Area | Symptom | Root cause | Fix |
|------|---------|------------|-----|
| Board bring-up | No LED after the first HSE build | Wrong board feature: Core407V image drives PE1, board is F4VE with PA6/PA7 | Use `board-f4ve`, verify the artifact before debugging clocks |
| Flashing | New build appeared to have no effect | Last cargo feature build overwrote the shared target ELF; flash script wrote the stale image | `flash-dfu.sh` rebuilds the default image when no ELF is passed; check strings before flashing |
| USB | No `cafe:4001` device | Stale HSI-only ELF was flashed; HSI cannot produce 48 MHz | Rebuild the HSE default image, then flash |
| FIDO2 | `fido2-token -I` reported `nocbor` and fell back to U2F | CTAP2 CBOR response sent without the leading status byte | Prefix `0x00` on success, status only on error |
| FIDO2 probe | PING/GetInfo timed out on channels beginning with `0x00` | Linux hidraw writes need a leading report ID byte; probe wrote 64 bytes instead of 65 | Prepend `0x00` on every hidraw write |
| Enumeration | One `device descriptor read/64, error -110` after a DFU leave | Not root-caused; passed on replug | Replug once; revisit if it becomes frequent |

## Cross-cutting lessons

1. **Verify the artifact, not the intent.** Board feature, LED pin, product
   string and ELF contents all live in the binary. Check them before blaming the
   clock or the protocol.
2. **Feature builds share a target directory.** "It built" does not mean "the
   file on disk is the configuration you meant to flash".
3. **Use the cheapest observable that proves the claim.** An LED proves the CPU
   runs; a USB enumeration proves the 48 MHz clock; an echo proves the data path.
4. **Status bytes are part of the framing.** CTAP2 CBOR responses are
   `status || CBOR`, not raw CBOR.
5. **Compare with a reference host.** libfido2 and python-fido2 are the ground
   truth for the host side. When a custom probe disagrees, diff the bytes.
6. **Keep a no-probe debugging path.** DFU flashing, USB CDC and the raw hidraw
   probe made progress possible without SWD or RTT.
7. **Record the wrong turns.** The wrong-board and stale-ELF mistakes explain
   more about embedded work than the successful builds do.

## Open questions

- FTDI/CP210x adapter chip, pin order and logic level are still unidentified.
- The 18-pin SWD/USART1 header is undocumented and unused.
- USB connector type (Mini-B on the V2.0 schematic) and the R21 D+ pull-up are
  unverified on the Ver 3.6 board.
- The occasional first-enumeration timeout after DFU has not been root-caused.
- A HID-only build works, but the composite HID plus CDC device is the current
  default and needs no special host setup.

## Next

1. Assemble the avalanche-diode entropy circuit and screen raw bits.
2. Implement health tests and a DRBG, with host-side deterministic vectors.
3. Add SHA-256, HMAC, ECDSA P-256 and CBOR decoding with published test vectors.
4. Implement `makeCredential` and `getAssertion` with the button as user
   presence.
5. Test with `python-fido2` or `libfido2` against a throwaway relying party.

## Template for the next entry

````markdown
## YYYY-MM-DD - Title

**Goal.** What we wanted to prove or build.

**Changes.** Files and behavior that changed. Include the commit hash.

**Findings.** What the hardware, logs or tests showed.

**Problems.**

- **Symptom.** What the user or host saw.
- **Root cause.** The actual explanation, or "unknown" with the evidence.
- **Fix.** What changed, and how it was verified.

**Verification.**

```text
exact commands and output
```

**Decisions.** Anything that changes the plan or the architecture.

**Next.** The next concrete step.
````
