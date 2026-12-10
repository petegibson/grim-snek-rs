#[doc = "Register `AHBCLKCTRL0` reader"]
pub type R = crate::R<Ahbclkctrl0Spec>;
#[doc = "Register `AHBCLKCTRL0` writer"]
pub type W = crate::W<Ahbclkctrl0Spec>;
#[doc = "Field `ROM` reader - Enables the clock for the Boot ROM. 0 = Disable; 1 = Enable."]
pub type RomR = crate::BitReader;
#[doc = "Field `ROM` writer - Enables the clock for the Boot ROM. 0 = Disable; 1 = Enable."]
pub type RomW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLASH` reader - Enables the clock for the flash controller. 0 = Disable; 1 = Enable. This clock is needed for flash programming, not for flash read."]
pub type FlashR = crate::BitReader;
#[doc = "Field `FLASH` writer - Enables the clock for the flash controller. 0 = Disable; 1 = Enable. This clock is needed for flash programming, not for flash read."]
pub type FlashW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FMC` reader - Enables the clock for the Flash accelerator. 0 = Disable; 1 = Enable. This clock is needed if the flash is being read."]
pub type FmcR = crate::BitReader;
#[doc = "Field `FMC` writer - Enables the clock for the Flash accelerator. 0 = Disable; 1 = Enable. This clock is needed if the flash is being read."]
pub type FmcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INPUTMUX` reader - Enables the clock for the input muxes. 0 = Disable; 1 = Enable."]
pub type InputmuxR = crate::BitReader;
#[doc = "Field `INPUTMUX` writer - Enables the clock for the input muxes. 0 = Disable; 1 = Enable."]
pub type InputmuxW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `IOCON` reader - Enables the clock for the IOCON block. 0 = Disable; 1 = Enable."]
pub type IoconR = crate::BitReader;
#[doc = "Field `IOCON` writer - Enables the clock for the IOCON block. 0 = Disable; 1 = Enable."]
pub type IoconW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO0` reader - Enables the clock for the GPIO0 port registers. 0 = Disable; 1 = Enable."]
pub type Gpio0R = crate::BitReader;
#[doc = "Field `GPIO0` writer - Enables the clock for the GPIO0 port registers. 0 = Disable; 1 = Enable."]
pub type Gpio0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO1` reader - Enables the clock for the GPIO1 port registers. 0 = Disable; 1 = Enable."]
pub type Gpio1R = crate::BitReader;
#[doc = "Field `GPIO1` writer - Enables the clock for the GPIO1 port registers. 0 = Disable; 1 = Enable."]
pub type Gpio1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PINT` reader - Enables the clock for the pin interrupt block.0 = Disable; 1 = Enable."]
pub type PintR = crate::BitReader;
#[doc = "Field `PINT` writer - Enables the clock for the pin interrupt block.0 = Disable; 1 = Enable."]
pub type PintW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GINT` reader - Enables the clock for the grouped pin interrupt block. 0 = Disable; 1 = Enable."]
pub type GintR = crate::BitReader;
#[doc = "Field `GINT` writer - Enables the clock for the grouped pin interrupt block. 0 = Disable; 1 = Enable."]
pub type GintW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DMA0` reader - Enables the clock for the DMA0 controller. 0 = Disable; 1 = Enable."]
pub type Dma0R = crate::BitReader;
#[doc = "Field `DMA0` writer - Enables the clock for the DMA0 controller. 0 = Disable; 1 = Enable."]
pub type Dma0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CRC` reader - Enables the clock for the CRC engine. 0 = Disable; 1 = Enable."]
pub type CrcR = crate::BitReader;
#[doc = "Field `CRC` writer - Enables the clock for the CRC engine. 0 = Disable; 1 = Enable."]
pub type CrcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WWDT` reader - Enables the clock for the Watchdog Timer. 0 = Disable; 1 = Enable."]
pub type WwdtR = crate::BitReader;
#[doc = "Field `WWDT` writer - Enables the clock for the Watchdog Timer. 0 = Disable; 1 = Enable."]
pub type WwdtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RTC` reader - Enables the bus clock for the RTC. 0 = Disable; 1 = Enable."]
pub type RtcR = crate::BitReader;
#[doc = "Field `RTC` writer - Enables the bus clock for the RTC. 0 = Disable; 1 = Enable."]
pub type RtcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADC0` reader - Enables the clock for the ADC0 register interface. 0 = Disable; 1 = Enable."]
pub type Adc0R = crate::BitReader;
#[doc = "Field `ADC0` writer - Enables the clock for the ADC0 register interface. 0 = Disable; 1 = Enable."]
pub type Adc0W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1 - Enables the clock for the Boot ROM. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn rom(&self) -> RomR {
        RomR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 7 - Enables the clock for the flash controller. 0 = Disable; 1 = Enable. This clock is needed for flash programming, not for flash read."]
    #[inline(always)]
    pub fn flash(&self) -> FlashR {
        FlashR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Enables the clock for the Flash accelerator. 0 = Disable; 1 = Enable. This clock is needed if the flash is being read."]
    #[inline(always)]
    pub fn fmc(&self) -> FmcR {
        FmcR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 11 - Enables the clock for the input muxes. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn inputmux(&self) -> InputmuxR {
        InputmuxR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 13 - Enables the clock for the IOCON block. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn iocon(&self) -> IoconR {
        IoconR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Enables the clock for the GPIO0 port registers. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn gpio0(&self) -> Gpio0R {
        Gpio0R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Enables the clock for the GPIO1 port registers. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn gpio1(&self) -> Gpio1R {
        Gpio1R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 18 - Enables the clock for the pin interrupt block.0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn pint(&self) -> PintR {
        PintR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Enables the clock for the grouped pin interrupt block. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn gint(&self) -> GintR {
        GintR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Enables the clock for the DMA0 controller. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn dma0(&self) -> Dma0R {
        Dma0R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Enables the clock for the CRC engine. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn crc(&self) -> CrcR {
        CrcR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Enables the clock for the Watchdog Timer. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn wwdt(&self) -> WwdtR {
        WwdtR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Enables the bus clock for the RTC. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn rtc(&self) -> RtcR {
        RtcR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 27 - Enables the clock for the ADC0 register interface. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn adc0(&self) -> Adc0R {
        Adc0R::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1 - Enables the clock for the Boot ROM. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn rom(&mut self) -> RomW<'_, Ahbclkctrl0Spec> {
        RomW::new(self, 1)
    }
    #[doc = "Bit 7 - Enables the clock for the flash controller. 0 = Disable; 1 = Enable. This clock is needed for flash programming, not for flash read."]
    #[inline(always)]
    pub fn flash(&mut self) -> FlashW<'_, Ahbclkctrl0Spec> {
        FlashW::new(self, 7)
    }
    #[doc = "Bit 8 - Enables the clock for the Flash accelerator. 0 = Disable; 1 = Enable. This clock is needed if the flash is being read."]
    #[inline(always)]
    pub fn fmc(&mut self) -> FmcW<'_, Ahbclkctrl0Spec> {
        FmcW::new(self, 8)
    }
    #[doc = "Bit 11 - Enables the clock for the input muxes. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn inputmux(&mut self) -> InputmuxW<'_, Ahbclkctrl0Spec> {
        InputmuxW::new(self, 11)
    }
    #[doc = "Bit 13 - Enables the clock for the IOCON block. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn iocon(&mut self) -> IoconW<'_, Ahbclkctrl0Spec> {
        IoconW::new(self, 13)
    }
    #[doc = "Bit 14 - Enables the clock for the GPIO0 port registers. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn gpio0(&mut self) -> Gpio0W<'_, Ahbclkctrl0Spec> {
        Gpio0W::new(self, 14)
    }
    #[doc = "Bit 15 - Enables the clock for the GPIO1 port registers. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn gpio1(&mut self) -> Gpio1W<'_, Ahbclkctrl0Spec> {
        Gpio1W::new(self, 15)
    }
    #[doc = "Bit 18 - Enables the clock for the pin interrupt block.0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn pint(&mut self) -> PintW<'_, Ahbclkctrl0Spec> {
        PintW::new(self, 18)
    }
    #[doc = "Bit 19 - Enables the clock for the grouped pin interrupt block. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn gint(&mut self) -> GintW<'_, Ahbclkctrl0Spec> {
        GintW::new(self, 19)
    }
    #[doc = "Bit 20 - Enables the clock for the DMA0 controller. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn dma0(&mut self) -> Dma0W<'_, Ahbclkctrl0Spec> {
        Dma0W::new(self, 20)
    }
    #[doc = "Bit 21 - Enables the clock for the CRC engine. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn crc(&mut self) -> CrcW<'_, Ahbclkctrl0Spec> {
        CrcW::new(self, 21)
    }
    #[doc = "Bit 22 - Enables the clock for the Watchdog Timer. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn wwdt(&mut self) -> WwdtW<'_, Ahbclkctrl0Spec> {
        WwdtW::new(self, 22)
    }
    #[doc = "Bit 23 - Enables the bus clock for the RTC. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn rtc(&mut self) -> RtcW<'_, Ahbclkctrl0Spec> {
        RtcW::new(self, 23)
    }
    #[doc = "Bit 27 - Enables the clock for the ADC0 register interface. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub fn adc0(&mut self) -> Adc0W<'_, Ahbclkctrl0Spec> {
        Adc0W::new(self, 27)
    }
}
#[doc = "AHB Clock control n\n\nYou can [`read`](crate::Reg::read) this register and get [`ahbclkctrl0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahbclkctrl0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ahbclkctrl0Spec;
impl crate::RegisterSpec for Ahbclkctrl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ahbclkctrl0::R`](R) reader structure"]
impl crate::Readable for Ahbclkctrl0Spec {}
#[doc = "`write(|w| ..)` method takes [`ahbclkctrl0::W`](W) writer structure"]
impl crate::Writable for Ahbclkctrl0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AHBCLKCTRL0 to value 0x0183"]
impl crate::Resettable for Ahbclkctrl0Spec {
    const RESET_VALUE: u32 = 0x0183;
}
