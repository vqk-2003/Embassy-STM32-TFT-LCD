#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_stm32::{
    bind_interrupts, dma,
    gpio::{Level, Output, Speed},
    peripherals,
    spi::{self, Spi},
    time::Hertz,
};
use embassy_tft::St7735s;
use embassy_time::{Delay, Timer};
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irq {
    DMA1_CHANNEL2 => dma::InterruptHandler<peripherals::DMA1_CH2>;
    DMA1_CHANNEL3 => dma::InterruptHandler<peripherals::DMA1_CH3>;
});

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let mut config = embassy_stm32::Config::default();
    {
        use embassy_stm32::rcc::*;
        config.rcc.hse = Some(Hse {
            freq: Hertz(8_000_000),
            // Oscillator for bluepill, Bypass for nucleos.
            mode: HseMode::Oscillator,
        });
        config.rcc.pll = Some(Pll {
            src: PllSource::HSE,
            prediv: PllPreDiv::DIV1,
            mul: PllMul::MUL9,
        });
        config.rcc.sys = Sysclk::PLL1_P;
        config.rcc.ahb_pre = AHBPrescaler::DIV1;
        config.rcc.apb1_pre = APBPrescaler::DIV2;
        config.rcc.apb2_pre = APBPrescaler::DIV1;
    }
    let p = embassy_stm32::init(config);

    let mut config = spi::Config::default();
    config.frequency = Hertz(1_000_000);
    let spi = Spi::new(
        p.SPI1, p.PA5, p.PA7, p.PA6, p.DMA1_CH3, p.DMA1_CH2, Irq, config,
    );

    let res = Output::new(p.PA2, Level::High, Speed::Low);
    let dc = Output::new(p.PA3, Level::Low, Speed::Low);

    let mut tft = St7735s::new(spi, res, dc);

    Timer::after_millis(1000).await;

    let mut delay = Delay;
    tft.init(&mut delay).await.unwrap();

    loop {
        tft.draw((0, 0, 0)).await.unwrap();
        Timer::after_millis(1000).await;

        tft.draw((255, 0, 0)).await.unwrap();
        Timer::after_millis(1000).await;
    }
}
