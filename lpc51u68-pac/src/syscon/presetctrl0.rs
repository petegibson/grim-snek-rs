#[doc = "Register `PRESETCTRL0` reader"]
pub type R = crate::R<Presetctrl0Spec>;
#[doc = "Register `PRESETCTRL0` writer"]
pub type W = crate::W<Presetctrl0Spec>;
#[doc = "Field `FLASH_RST` reader - Flash controller reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type FlashRstR = crate::BitReader;
#[doc = "Field `FLASH_RST` writer - Flash controller reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type FlashRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FMC_RST` reader - Flash accelerator reset control. Note that the FMC must not be reset while executing from flash, and must be reconfigured after reset. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type FmcRstR = crate::BitReader;
#[doc = "Field `FMC_RST` writer - Flash accelerator reset control. Note that the FMC must not be reset while executing from flash, and must be reconfigured after reset. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type FmcRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MUX_RST` reader - Input mux reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type MuxRstR = crate::BitReader;
#[doc = "Field `MUX_RST` writer - Input mux reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type MuxRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `IOCON_RST` reader - IOCON reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type IoconRstR = crate::BitReader;
#[doc = "Field `IOCON_RST` writer - IOCON reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type IoconRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO0_RST` reader - GPIO0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Gpio0RstR = crate::BitReader;
#[doc = "Field `GPIO0_RST` writer - GPIO0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Gpio0RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO1_RST` reader - GPIO1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Gpio1RstR = crate::BitReader;
#[doc = "Field `GPIO1_RST` writer - GPIO1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Gpio1RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PINT_RST` reader - Pin interrupt (PINT) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type PintRstR = crate::BitReader;
#[doc = "Field `PINT_RST` writer - Pin interrupt (PINT) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type PintRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GINT_RST` reader - Grouped interrupt (GINT) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type GintRstR = crate::BitReader;
#[doc = "Field `GINT_RST` writer - Grouped interrupt (GINT) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type GintRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DMA0_RST` reader - DMA0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Dma0RstR = crate::BitReader;
#[doc = "Field `DMA0_RST` writer - DMA0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Dma0RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CRC_RST` reader - CRC generator reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type CrcRstR = crate::BitReader;
#[doc = "Field `CRC_RST` writer - CRC generator reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type CrcRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WWDT_RST` reader - Watchdog timer reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type WwdtRstR = crate::BitReader;
#[doc = "Field `WWDT_RST` writer - Watchdog timer reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type WwdtRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADC0_RST` reader - ADC0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Adc0RstR = crate::BitReader;
#[doc = "Field `ADC0_RST` writer - ADC0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
pub type Adc0RstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 7 - Flash controller reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn flash_rst(&self) -> FlashRstR {
        FlashRstR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Flash accelerator reset control. Note that the FMC must not be reset while executing from flash, and must be reconfigured after reset. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fmc_rst(&self) -> FmcRstR {
        FmcRstR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 11 - Input mux reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn mux_rst(&self) -> MuxRstR {
        MuxRstR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 13 - IOCON reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn iocon_rst(&self) -> IoconRstR {
        IoconRstR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - GPIO0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn gpio0_rst(&self) -> Gpio0RstR {
        Gpio0RstR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - GPIO1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn gpio1_rst(&self) -> Gpio1RstR {
        Gpio1RstR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 18 - Pin interrupt (PINT) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn pint_rst(&self) -> PintRstR {
        PintRstR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Grouped interrupt (GINT) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn gint_rst(&self) -> GintRstR {
        GintRstR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - DMA0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn dma0_rst(&self) -> Dma0RstR {
        Dma0RstR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - CRC generator reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn crc_rst(&self) -> CrcRstR {
        CrcRstR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Watchdog timer reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn wwdt_rst(&self) -> WwdtRstR {
        WwdtRstR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 27 - ADC0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn adc0_rst(&self) -> Adc0RstR {
        Adc0RstR::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 7 - Flash controller reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn flash_rst(&mut self) -> FlashRstW<'_, Presetctrl0Spec> {
        FlashRstW::new(self, 7)
    }
    #[doc = "Bit 8 - Flash accelerator reset control. Note that the FMC must not be reset while executing from flash, and must be reconfigured after reset. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn fmc_rst(&mut self) -> FmcRstW<'_, Presetctrl0Spec> {
        FmcRstW::new(self, 8)
    }
    #[doc = "Bit 11 - Input mux reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn mux_rst(&mut self) -> MuxRstW<'_, Presetctrl0Spec> {
        MuxRstW::new(self, 11)
    }
    #[doc = "Bit 13 - IOCON reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn iocon_rst(&mut self) -> IoconRstW<'_, Presetctrl0Spec> {
        IoconRstW::new(self, 13)
    }
    #[doc = "Bit 14 - GPIO0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn gpio0_rst(&mut self) -> Gpio0RstW<'_, Presetctrl0Spec> {
        Gpio0RstW::new(self, 14)
    }
    #[doc = "Bit 15 - GPIO1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn gpio1_rst(&mut self) -> Gpio1RstW<'_, Presetctrl0Spec> {
        Gpio1RstW::new(self, 15)
    }
    #[doc = "Bit 18 - Pin interrupt (PINT) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn pint_rst(&mut self) -> PintRstW<'_, Presetctrl0Spec> {
        PintRstW::new(self, 18)
    }
    #[doc = "Bit 19 - Grouped interrupt (GINT) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn gint_rst(&mut self) -> GintRstW<'_, Presetctrl0Spec> {
        GintRstW::new(self, 19)
    }
    #[doc = "Bit 20 - DMA0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn dma0_rst(&mut self) -> Dma0RstW<'_, Presetctrl0Spec> {
        Dma0RstW::new(self, 20)
    }
    #[doc = "Bit 21 - CRC generator reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn crc_rst(&mut self) -> CrcRstW<'_, Presetctrl0Spec> {
        CrcRstW::new(self, 21)
    }
    #[doc = "Bit 22 - Watchdog timer reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn wwdt_rst(&mut self) -> WwdtRstW<'_, Presetctrl0Spec> {
        WwdtRstW::new(self, 22)
    }
    #[doc = "Bit 27 - ADC0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub fn adc0_rst(&mut self) -> Adc0RstW<'_, Presetctrl0Spec> {
        Adc0RstW::new(self, 27)
    }
}
#[doc = "Peripheral reset control n\n\nYou can [`read`](crate::Reg::read) this register and get [`presetctrl0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`presetctrl0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Presetctrl0Spec;
impl crate::RegisterSpec for Presetctrl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`presetctrl0::R`](R) reader structure"]
impl crate::Readable for Presetctrl0Spec {}
#[doc = "`write(|w| ..)` method takes [`presetctrl0::W`](W) writer structure"]
impl crate::Writable for Presetctrl0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PRESETCTRL0 to value 0"]
impl crate::Resettable for Presetctrl0Spec {}
