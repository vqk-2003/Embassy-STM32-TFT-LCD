#![no_std]

use embedded_hal::digital::OutputPin;
use embedded_hal_async::{delay::DelayNs, spi::SpiBus};

pub struct St7735s<SPI, RES, DC> {
    spi: SPI,
    res: RES,
    dc: DC,
    x1: u8,
    y1: u8,
    x2: u8,
    y2: u8,
}

impl<SPI, RES, DC> St7735s<SPI, RES, DC>
where
    SPI: SpiBus,
    RES: OutputPin,
    DC: OutputPin,
{
    pub fn new(spi: SPI, res: RES, dc: DC) -> Self {
        Self {
            spi,
            res,
            dc,
            x1: 0,
            y1: 0,
            x2: 128,
            y2: 160,
        }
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

    async fn set_pixel_format(&mut self) -> Result<(), SPI::Error> {
        self.dc.set_low().unwrap();
        const COLMOD: u8 = 0x3A;
        self.spi.write(&[COLMOD]).await?;

        self.dc.set_high().unwrap();
        const SIXTEEN_BIT: u8 = 5;
        self.spi.write(&[SIXTEEN_BIT]).await?;
        Ok(())
    }

    async fn set_lut(&mut self) -> Result<(), SPI::Error> {
        self.dc.set_low().unwrap();
        const RGBSET: u8 = 0x2D;
        self.spi.write(&[RGBSET]).await?;

        self.dc.set_high().unwrap();
        for i in 0..128 {
            self.spi.write(&[i]).await?;
        }
        Ok(())
    }

    pub async fn init<DELAY: DelayNs>(&mut self, delay: &mut DELAY) -> Result<(), SPI::Error> {
        self.hardware_reset(delay).await;
        self.software_reset(delay).await?;
        self.sleep_out_mode(delay).await?;
        self.display_on().await?;
        self.set_pixel_format().await?;
        self.set_lut().await?;
        Ok(())
    }

    pub async fn set_window(&mut self, x1: u8, y1: u8, x2: u8, y2: u8) -> Result<(), SPI::Error> {
        self.x1 = x1;
        self.y1 = y1;
        self.x2 = x2;
        self.y2 = y2;

        self.dc.set_low().unwrap();
        const CASET: u8 = 0x2A;
        self.spi.write(&[CASET]).await?;

        self.dc.set_high().unwrap();
        self.spi.write(&[0, x1, 0, x2]).await?;

        self.dc.set_low().unwrap();
        const RASET: u8 = 0x2B;
        self.spi.write(&[RASET]).await?;

        self.dc.set_high().unwrap();
        self.spi.write(&[0, y1, 0, y2]).await?;
        Ok(())
    }

    pub async fn draw(&mut self, mut rgb: (u8, u8, u8)) -> Result<(), SPI::Error> {
        rgb.0 = rgb.0 & 0b00111111;
        rgb.1 = rgb.1 & 0b00111111;
        rgb.2 = rgb.2 & 0b00111111;
        let mut buffer = [0u8; 2];
        buffer[0] = (rgb.0 << 3) | (rgb.1 >> 3);
        buffer[1] = rgb.2 | (rgb.1 << 5);

        self.dc.set_low().unwrap();
        const RAMWR: u8 = 0x2C;
        self.spi.write(&[RAMWR]).await?;

        self.dc.set_high().unwrap();
        for _ in self.y1..=self.y2 {
            for _ in self.x1..=self.x2 {
                self.spi.write(&buffer).await?;
            }
        }
        Ok(())
    }
}
