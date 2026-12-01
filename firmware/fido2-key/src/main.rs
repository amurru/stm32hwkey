#![no_std]
#![no_main]

//! FIDO2 security key firmware.
//!
//! Phase 0 brought up the board: HSE PLL at 168 MHz, a 48 MHz USB clock, and a
//! USB CDC ACM console. Phase 3 starts the authenticator itself: this build
//! exposes a FIDO2 HID interface (usage page `0xF1D0`, 64-byte reports) and
//! answers the CTAP2 `authenticatorGetInfo` command.
//!
//! Select the board with a cargo feature:
//!   board-f4ve     (default) LEDs PA6/PA7, active low
//!   board-devebox  LED PA1, active low
//!   board-core407v external LED on PE1, active high
//!
//! Clock and USB:
//!   clock-hse      (default) 8 MHz HSE PLL: 168 MHz SYSCLK and 48 MHz USB
//!   cdc-console    (default) keep the USB CDC ACM debug console alongside HID
//!
//! Build with `--no-default-features --features board-f4ve` to get the HSI
//! fallback. That build is LED-only, because USB needs the 48 MHz clock.
//!
//! See `firmware/boards/dollatek-f407vet6/README.md`.

mod cbor;
mod ctap;
mod hid;

use defmt::info;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::Timer;
use panic_probe as _;

#[cfg(all(feature = "clock-hse", not(feature = "cdc-console")))]
use embassy_futures::join::join3;
#[cfg(all(feature = "clock-hse", feature = "cdc-console"))]
use embassy_futures::join::join4;
#[cfg(feature = "clock-hse")]
use embassy_stm32::bind_interrupts;
#[cfg(feature = "clock-hse")]
use embassy_stm32::peripherals::USB_OTG_FS;
#[cfg(feature = "clock-hse")]
use embassy_stm32::usb::{Driver as UsbDriver, InterruptHandler};
#[cfg(all(feature = "clock-hse", feature = "cdc-console"))]
use embassy_usb::class::cdc_acm::{CdcAcmClass, State as CdcState};
#[cfg(feature = "clock-hse")]
use embassy_usb::class::hid::{
    Config as HidConfig, HidBootProtocol, HidReaderWriter, HidSubclass, ReadError,
    State as HidState,
};
#[cfg(feature = "clock-hse")]
use embassy_usb::{Builder, Config as UsbConfig};

#[cfg(not(any(
    feature = "board-f4ve",
    feature = "board-devebox",
    feature = "board-core407v"
)))]
compile_error!("Select one board feature: board-f4ve, board-devebox or board-core407v");

#[cfg(feature = "clock-hse")]
bind_interrupts!(struct Irqs {
    OTG_FS => InterruptHandler<USB_OTG_FS>;
});

#[cfg(feature = "clock-hse")]
fn clock_config() -> embassy_stm32::Config {
    use embassy_stm32::rcc::*;

    let mut config = embassy_stm32::Config::default();
    config.rcc.hse = Some(Hse {
        freq: embassy_stm32::time::Hertz(8_000_000),
        mode: HseMode::Oscillator,
    });
    config.rcc.pll_src = PllSource::HSE;
    config.rcc.pll = Some(Pll {
        prediv: PllPreDiv::DIV4,
        mul: PllMul::MUL168,
        divp: Some(PllPDiv::DIV2),
        divq: Some(PllQDiv::DIV7),
        divr: None,
    });
    config.rcc.ahb_pre = AHBPrescaler::DIV1;
    config.rcc.apb1_pre = APBPrescaler::DIV4;
    config.rcc.apb2_pre = APBPrescaler::DIV2;
    config.rcc.sys = Sysclk::PLL1_P;
    config.rcc.mux.clk48sel = mux::Clk48sel::PLL1_Q;
    config
}

#[cfg(not(feature = "clock-hse"))]
fn clock_config() -> embassy_stm32::Config {
    Default::default()
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // The HSE crystal is marked 8.000 MHz and USB DFU proves it oscillates.
    // `clock-hse` is the default. 168 MHz SYSCLK and the 48 MHz USB branch are
    // both confirmed on hardware. HSI is still available as a fallback.
    let p = embassy_stm32::init(clock_config());
    #[cfg(feature = "clock-hse")]
    info!("hwkey phase 3: FIDO2 HID + GetInfo");
    #[cfg(not(feature = "clock-hse"))]
    info!("hwkey phase 0: blinky, default HSI clock");

    // Only one of the first three lines is compiled. `Output` is the same type
    // for every pin in embassy-stm32 0.6, so the loop below is shared.
    #[cfg(feature = "board-f4ve")]
    let mut led = Output::new(p.PA6, Level::High, Speed::Low); // D1, active low
    #[cfg(feature = "board-devebox")]
    let mut led = Output::new(p.PA1, Level::High, Speed::Low); // D2, active low
    #[cfg(feature = "board-core407v")]
    let mut led = Output::new(p.PE1, Level::Low, Speed::Low); // external LED

    // The F4VE has a second LED on PA7. Toggle both so at least one is visible
    // if a particular LED is not populated on this revision.
    #[cfg(feature = "board-f4ve")]
    let mut led2 = Output::new(p.PA7, Level::High, Speed::Low); // D3, active low

    let blink = async {
        loop {
            led.toggle();
            #[cfg(feature = "board-f4ve")]
            led2.toggle();
            Timer::after_millis(500).await;
        }
    };

    // USB needs the accurate 48 MHz clock, so the whole USB stack is compiled
    // only with the HSE clock. The HSI fallback stays LED-only on purpose.
    #[cfg(feature = "clock-hse")]
    {
        let mut ep_out_buffer = [0u8; 256];
        let mut config_descriptor = [0u8; 256];
        let mut bos_descriptor = [0u8; 256];
        let mut msos_descriptor = [0u8; 256];
        let mut control_buf = [0u8; 64];

        let driver = UsbDriver::new_fs(
            p.USB_OTG_FS,
            Irqs,
            p.PA12, // D+
            p.PA11, // D-
            &mut ep_out_buffer,
            Default::default(),
        );

        let mut usb_config = UsbConfig::new(0xCAFE, 0x4001);
        usb_config.manufacturer = Some("hwkey");
        usb_config.product = Some("hwkey FIDO2");
        usb_config.serial_number = Some("0001");
        usb_config.max_power = 100;

        // Both class states must outlive the builder.
        let mut hid_state = HidState::new();
        #[cfg(feature = "cdc-console")]
        let mut cdc_state = CdcState::new();

        let mut builder = Builder::new(
            driver,
            usb_config,
            &mut config_descriptor,
            &mut bos_descriptor,
            &mut msos_descriptor,
            &mut control_buf,
        );

        let hid_config = HidConfig {
            report_descriptor: &hid::REPORT_DESCRIPTOR,
            request_handler: None,
            poll_ms: 5,
            max_packet_size: hid::PACKET_SIZE as u16,
            hid_subclass: HidSubclass::No,
            hid_boot_protocol: HidBootProtocol::None,
        };
        let hid = HidReaderWriter::<_, { hid::PACKET_SIZE }, { hid::PACKET_SIZE }>::new(
            &mut builder,
            &mut hid_state,
            hid_config,
        );

        #[cfg(feature = "cdc-console")]
        let mut cdc = CdcAcmClass::new(&mut builder, &mut cdc_state, 64);

        let mut usb = builder.build();
        let (mut hid_reader, mut hid_writer) = hid.split();

        let mut transport = hid::CtapHid::new();
        let mut response = [0u8; ctap::MAX_RESPONSE];

        let fido_task = async move {
            let mut report = [0u8; hid::PACKET_SIZE];
            loop {
                match hid_reader.read(&mut report).await {
                    Ok(_) => {}
                    Err(ReadError::Disabled) => {
                        hid_reader.ready().await;
                        continue;
                    }
                    Err(_) => continue,
                }

                match transport.feed(&report) {
                    hid::Event::None => {}
                    hid::Event::Error { cid, code } => {
                        hid::send(&mut hid_writer, cid, hid::CMD_ERROR, &[code]).await;
                    }
                    hid::Event::Message(header) => match header.cmd {
                        hid::CMD_INIT => {
                            if header.len < 8 {
                                hid::send(
                                    &mut hid_writer,
                                    header.cid,
                                    hid::CMD_ERROR,
                                    &[hid::ERR_INVALID_LEN],
                                )
                                .await;
                                continue;
                            }

                            let mut nonce = [0u8; 8];
                            nonce.copy_from_slice(&transport.payload()[..8]);
                            let cid = transport.allocate_channel();

                            // CTAPHID_INIT response: nonce, new CID, protocol
                            // version, device version, capability flags.
                            let mut resp = [0u8; 17];
                            resp[..8].copy_from_slice(&nonce);
                            resp[8..12].copy_from_slice(&cid.to_be_bytes());
                            resp[12] = hid::HID_PROTOCOL_VERSION;
                            resp[13] = hid::DEVICE_VERSION_MAJOR;
                            resp[14] = hid::DEVICE_VERSION_MINOR;
                            resp[15] = hid::DEVICE_VERSION_BUILD;
                            resp[16] = hid::CAPABILITY_CBOR | hid::CAPABILITY_WINK;
                            hid::send(&mut hid_writer, header.cid, hid::CMD_INIT, &resp).await;
                        }
                        hid::CMD_PING => {
                            hid::send(
                                &mut hid_writer,
                                header.cid,
                                hid::CMD_PING,
                                transport.payload(),
                            )
                            .await;
                        }
                        hid::CMD_WINK => {
                            hid::send(&mut hid_writer, header.cid, hid::CMD_WINK, &[]).await;
                        }
                        hid::CMD_CBOR => {
                            let len = ctap::handle(transport.payload(), &mut response);
                            hid::send(&mut hid_writer, header.cid, hid::CMD_CBOR, &response[..len])
                                .await;
                        }
                        _ => {
                            hid::send(
                                &mut hid_writer,
                                header.cid,
                                hid::CMD_ERROR,
                                &[hid::ERR_INVALID_CMD],
                            )
                            .await;
                        }
                    },
                }
            }
        };

        #[cfg(feature = "cdc-console")]
        let cdc_task = async move {
            let mut buf = [0u8; 64];
            loop {
                cdc.wait_connection().await;
                info!("USB CDC connected");
                cdc.write_packet(b"hwkey FIDO2 CDC console\r\n").await.ok();

                loop {
                    match cdc.read_packet(&mut buf).await {
                        Ok(0) => {}
                        Ok(n) => {
                            if cdc.write_packet(&buf[..n]).await.is_err() {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
                info!("USB CDC disconnected");
            }
        };

        #[cfg(feature = "cdc-console")]
        join4(usb.run(), fido_task, cdc_task, blink).await;
        #[cfg(not(feature = "cdc-console"))]
        join3(usb.run(), fido_task, blink).await;
    }

    #[cfg(not(feature = "clock-hse"))]
    blink.await;
}
