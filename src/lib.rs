#![no_std]

use embedded_hal::digital::OutputPin;
use embedded_hal_async::{delay::DelayNs, spi::SpiBus};

pub struct St7735s<SPI, RES, DC> {
    spi: SPI,
    res: RES,
    dc: DC,
}

impl<SPI, RES, DC> St7735s<SPI, RES, DC>
where
    SPI: SpiBus,
    RES: OutputPin,
    DC: OutputPin,
{
    pub fn new(spi: SPI, res: RES, dc: DC) -> Self {
        Self { spi, res, dc }
    }

    async fn hardware_reset<DELAY: DelayNs>(&mut self, delay: &mut DELAY) {
        self.res.set_low().unwrap();
        delay.delay_us(10).await;
        self.res.set_high().unwrap();
        delay.delay_ms(120).await;
    }

    async fn software_reset<DELAY: DelayNs>(
        &mut self,
        delay: &mut DELAY,
    ) -> Result<(), SPI::Error> {
        self.dc.set_low().unwrap();
        const SWRESET: u8 = 0x01;
        self.spi.write(&[SWRESET]).await?;
        delay.delay_ms(120).await;
        Ok(())
    }

    async fn sleep_out_mode<DELAY: DelayNs>(
        &mut self,
        delay: &mut DELAY,
    ) -> Result<(), SPI::Error> {
        self.dc.set_low().unwrap();
        const SLPOUT: u8 = 0x11;
        self.spi.write(&[SLPOUT]).await?;
        delay.delay_ms(120).await;
        Ok(())
    }

    async fn display_on(&mut self) -> Result<(), SPI::Error> {
        self.dc.set_low().unwrap();
        const DISPON: u8 = 0x29;
        self.spi.write(&[DISPON]).await?;
        Ok(())
    }

    async fn color_display_mode(&mut self) -> Result<(), SPI::Error> {
        Ok(())
    }

    pub async fn init<DELAY: DelayNs>(&mut self, delay: &mut DELAY) -> Result<(), SPI::Error> {
        self.hardware_reset(delay).await;
        self.software_reset(delay).await?;
        self.sleep_out_mode(delay).await?;
        self.display_on().await?;
        Ok(())
    }

    pub async fn draw(&mut self, rgb: (u8, u8, u8)) -> Result<(), SPI::Error> {
        self.dc.set_low().unwrap();
        const RAMWR: u8 = 0x2C;
        self.spi.write(&[RAMWR]).await?;
        self.dc.set_high().unwrap();
        for _ in 0..160 {
            for _ in 0..128 {
                self.spi.write(&[rgb.0, rgb.1, rgb.2]).await?;
            }
        }
        Ok(())
    }
}
