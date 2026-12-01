#![no_std]
#![no_main]

//! Phase 0 bring-up for the FIDO2 key.
//!
//! This is a board-identification blinky plus a USB CDC ACM serial port. It
//! proves the toolchain, target, linker script, the selected LED pin, the HSE
//! clock tree and USB enumeration.
//!
//! Select the board with a cargo feature:
//!   board-f4ve     (default) LEDs PA6/PA7, active low
//!   board-devebox  LED PA1, active low
//!   board-core407v external LED on PE1, active high
//!
//! Clock and USB:
//!   clock-hse      (default) 8 MHz HSE PLL: 168 MHz SYSCLK and 48 MHz USB,
//!                  plus the USB CDC ACM console
//!
//! Build with `--no-default-features --features board-f4ve` to get the HSI
//! fallback. That build is LED-only, because USB needs the 48 MHz clock.
//!
//! See `firmware/boards/dollatek-f407vet6/README.md`.

use defmt::info;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::Timer;
use panic_probe as _;

#[cfg(feature = "clock-hse")]
use embassy_futures::join::join3;
#[cfg(feature = "clock-hse")]
use embassy_stm32::bind_interrupts;
#[cfg(feature = "clock-hse")]
use embassy_stm32::peripherals::USB_OTG_FS;
#[cfg(feature = "clock-hse")]
use embassy_stm32::usb::{Driver as UsbDriver, InterruptHandler};
#[cfg(feature = "clock-hse")]
use embassy_usb::class::cdc_acm::{CdcAcmClass, State as CdcState};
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
    info!("hwkey phase 0: 8 MHz HSE -> 168 MHz, USB CDC ACM");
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

    // USB CDC ACM needs the accurate 48 MHz clock, so it is compiled only with
    // the HSE clock. The HSI fallback stays LED-only on purpose.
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
        usb_config.product = Some("hwkey phase 0 CDC ACM");
        usb_config.serial_number = Some("0001");
        usb_config.max_power = 100;

        let mut cdc_state = CdcState::new();
        let mut builder = Builder::new(
            driver,
            usb_config,
            &mut config_descriptor,
            &mut bos_descriptor,
            &mut msos_descriptor,
            &mut control_buf,
        );

        let mut class = CdcAcmClass::new(&mut builder, &mut cdc_state, 64);
        let mut usb = builder.build();

        let echo = async {
            let mut buf = [0u8; 64];
            loop {
                class.wait_connection().await;
                info!("USB CDC connected");
                class.write_packet(b"hwkey phase 0 CDC ACM\r\n").await.ok();

                loop {
                    match class.read_packet(&mut buf).await {
                        Ok(0) => {}
                        Ok(n) => {
                            if class.write_packet(&buf[..n]).await.is_err() {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
                info!("USB CDC disconnected");
            }
        };

        join3(usb.run(), echo, blink).await;
    }

    #[cfg(not(feature = "clock-hse"))]
    blink.await;
}
