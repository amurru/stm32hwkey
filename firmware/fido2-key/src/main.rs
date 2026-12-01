#![no_std]
#![no_main]

//! Phase 0 bring-up for the FIDO2 key.
//!
//! This is a board-identification blinky, not the authenticator yet. It proves
//! the toolchain, target, linker script, RTT logging and the selected LED pin.
//!
//! Select the board with a cargo feature:
//!   board-f4ve     (default) LEDs PA6/PA7, active low
//!   board-devebox  LED PA1, active low
//!   board-core407v external LED on PE1, active high
//!
//! Optional clock feature:
//!   clock-hse      (default) 8 MHz HSE PLL: 168 MHz SYSCLK and 48 MHz USB
//!
//! Build with `--no-default-features --features board-f4ve` to use HSI instead.
//!
//! See `firmware/boards/dollatek-f407vet6/README.md`.

use defmt::info;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::Timer;
use panic_probe as _;

#[cfg(not(any(
    feature = "board-f4ve",
    feature = "board-devebox",
    feature = "board-core407v"
)))]
compile_error!("Select one board feature: board-f4ve, board-devebox or board-core407v");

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
    // `clock-hse` is the default. 168 MHz SYSCLK is confirmed on hardware and
    // the 48 MHz USB branch is configured. HSI is still available as a fallback.
    let p = embassy_stm32::init(clock_config());
    #[cfg(feature = "clock-hse")]
    info!("hwkey phase 0: blinky, 8 MHz HSE -> 168 MHz / 48 MHz USB clock");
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

    loop {
        led.toggle();
        #[cfg(feature = "board-f4ve")]
        led2.toggle();
        Timer::after_millis(500).await;
    }
}
