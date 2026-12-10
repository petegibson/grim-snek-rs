#[doc = "Register `PDRUNCFG0` reader"]
pub type R = crate::R<Pdruncfg0Spec>;
#[doc = "Register `PDRUNCFG0` writer"]
pub type W = crate::W<Pdruncfg0Spec>;
#[doc = "Field `PDEN_FRO` reader - FRO oscillator. 0 = Powered; 1 = Powered down."]
pub type PdenFroR = crate::BitReader;
#[doc = "Field `PDEN_FRO` writer - FRO oscillator. 0 = Powered; 1 = Powered down."]
pub type PdenFroW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDEN_TS` reader - Temp sensor. 0 = Powered; 1 = Powered down."]
pub type PdenTsR = crate::BitReader;
#[doc = "Field `PDEN_TS` writer - Temp sensor. 0 = Powered; 1 = Powered down."]
pub type PdenTsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDEN_BOD_RST` reader - Brown-out Detect reset. 0 = Powered; 1 = Powered down."]
pub type PdenBodRstR = crate::BitReader;
#[doc = "Field `PDEN_BOD_RST` writer - Brown-out Detect reset. 0 = Powered; 1 = Powered down."]
pub type PdenBodRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDEN_BOD_INTR` reader - Brown-out Detect interrupt. 0 = Powered; 1 = Powered down."]
pub type PdenBodIntrR = crate::BitReader;
#[doc = "Field `PDEN_BOD_INTR` writer - Brown-out Detect interrupt. 0 = Powered; 1 = Powered down."]
pub type PdenBodIntrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDEN_ADC0` reader - ADC0. 0 = Powered; 1 = Powered down."]
pub type PdenAdc0R = crate::BitReader;
#[doc = "Field `PDEN_ADC0` writer - ADC0. 0 = Powered; 1 = Powered down."]
pub type PdenAdc0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDEN_SRAM0` reader - SRAM0. 0 = Powered; 1 = Powered down."]
pub type PdenSram0R = crate::BitReader;
#[doc = "Field `PDEN_SRAM0` writer - SRAM0. 0 = Powered; 1 = Powered down."]
pub type PdenSram0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDEN_SRAMX` reader - SRAMX. 0 = Powered; 1 = Powered down."]
pub type PdenSramxR = crate::BitReader;
#[doc = "Field `PDEN_SRAMX` writer - SRAMX. 0 = Powered; 1 = Powered down."]
pub type PdenSramxW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDEN_ROM` reader - ROM. 0 = Powered; 1 = Powered down."]
pub type PdenRomR = crate::BitReader;
#[doc = "Field `PDEN_ROM` writer - ROM. 0 = Powered; 1 = Powered down."]
pub type PdenRomW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDEN_VDDA` reader - Vdda to the ADC, must be enabled for the ADC to work. Also see bit 23. 0 = Powered; 1 = Powered down."]
pub type PdenVddaR = crate::BitReader;
#[doc = "Field `PDEN_VDDA` writer - Vdda to the ADC, must be enabled for the ADC to work. Also see bit 23. 0 = Powered; 1 = Powered down."]
pub type PdenVddaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDEN_WDT_OSC` reader - Watchdog oscillator. 0 = Powered; 1 = Powered down."]
pub type PdenWdtOscR = crate::BitReader;
#[doc = "Field `PDEN_WDT_OSC` writer - Watchdog oscillator. 0 = Powered; 1 = Powered down."]
pub type PdenWdtOscW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDEN_USB_PHY` reader - USB pin interface. 0 = Powered; 1 = Powered down."]
pub type PdenUsbPhyR = crate::BitReader;
#[doc = "Field `PDEN_USB_PHY` writer - USB pin interface. 0 = Powered; 1 = Powered down."]
pub type PdenUsbPhyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDEN_SYS_PLL` reader - PLL0. 0 = Powered; 1 = Powered down."]
pub type PdenSysPllR = crate::BitReader;
#[doc = "Field `PDEN_SYS_PLL` writer - PLL0. 0 = Powered; 1 = Powered down."]
pub type PdenSysPllW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDEN_VREFP` reader - Vrefp to the ADC, must be enabled for the ADC to work. Also see bit 19. 0 = Powered; 1 = Powered down."]
pub type PdenVrefpR = crate::BitReader;
#[doc = "Field `PDEN_VREFP` writer - Vrefp to the ADC, must be enabled for the ADC to work. Also see bit 19. 0 = Powered; 1 = Powered down."]
pub type PdenVrefpW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 4 - FRO oscillator. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_fro(&self) -> PdenFroR {
        PdenFroR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - Temp sensor. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_ts(&self) -> PdenTsR {
        PdenTsR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Brown-out Detect reset. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_bod_rst(&self) -> PdenBodRstR {
        PdenBodRstR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Brown-out Detect interrupt. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_bod_intr(&self) -> PdenBodIntrR {
        PdenBodIntrR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 10 - ADC0. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_adc0(&self) -> PdenAdc0R {
        PdenAdc0R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 13 - SRAM0. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_sram0(&self) -> PdenSram0R {
        PdenSram0R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 16 - SRAMX. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_sramx(&self) -> PdenSramxR {
        PdenSramxR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - ROM. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_rom(&self) -> PdenRomR {
        PdenRomR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 19 - Vdda to the ADC, must be enabled for the ADC to work. Also see bit 23. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_vdda(&self) -> PdenVddaR {
        PdenVddaR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Watchdog oscillator. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_wdt_osc(&self) -> PdenWdtOscR {
        PdenWdtOscR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - USB pin interface. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_usb_phy(&self) -> PdenUsbPhyR {
        PdenUsbPhyR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - PLL0. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_sys_pll(&self) -> PdenSysPllR {
        PdenSysPllR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Vrefp to the ADC, must be enabled for the ADC to work. Also see bit 19. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_vrefp(&self) -> PdenVrefpR {
        PdenVrefpR::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 4 - FRO oscillator. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_fro(&mut self) -> PdenFroW<'_, Pdruncfg0Spec> {
        PdenFroW::new(self, 4)
    }
    #[doc = "Bit 6 - Temp sensor. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_ts(&mut self) -> PdenTsW<'_, Pdruncfg0Spec> {
        PdenTsW::new(self, 6)
    }
    #[doc = "Bit 7 - Brown-out Detect reset. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_bod_rst(&mut self) -> PdenBodRstW<'_, Pdruncfg0Spec> {
        PdenBodRstW::new(self, 7)
    }
    #[doc = "Bit 8 - Brown-out Detect interrupt. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_bod_intr(&mut self) -> PdenBodIntrW<'_, Pdruncfg0Spec> {
        PdenBodIntrW::new(self, 8)
    }
    #[doc = "Bit 10 - ADC0. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_adc0(&mut self) -> PdenAdc0W<'_, Pdruncfg0Spec> {
        PdenAdc0W::new(self, 10)
    }
    #[doc = "Bit 13 - SRAM0. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_sram0(&mut self) -> PdenSram0W<'_, Pdruncfg0Spec> {
        PdenSram0W::new(self, 13)
    }
    #[doc = "Bit 16 - SRAMX. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_sramx(&mut self) -> PdenSramxW<'_, Pdruncfg0Spec> {
        PdenSramxW::new(self, 16)
    }
    #[doc = "Bit 17 - ROM. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_rom(&mut self) -> PdenRomW<'_, Pdruncfg0Spec> {
        PdenRomW::new(self, 17)
    }
    #[doc = "Bit 19 - Vdda to the ADC, must be enabled for the ADC to work. Also see bit 23. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_vdda(&mut self) -> PdenVddaW<'_, Pdruncfg0Spec> {
        PdenVddaW::new(self, 19)
    }
    #[doc = "Bit 20 - Watchdog oscillator. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_wdt_osc(&mut self) -> PdenWdtOscW<'_, Pdruncfg0Spec> {
        PdenWdtOscW::new(self, 20)
    }
    #[doc = "Bit 21 - USB pin interface. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_usb_phy(&mut self) -> PdenUsbPhyW<'_, Pdruncfg0Spec> {
        PdenUsbPhyW::new(self, 21)
    }
    #[doc = "Bit 22 - PLL0. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_sys_pll(&mut self) -> PdenSysPllW<'_, Pdruncfg0Spec> {
        PdenSysPllW::new(self, 22)
    }
    #[doc = "Bit 23 - Vrefp to the ADC, must be enabled for the ADC to work. Also see bit 19. 0 = Powered; 1 = Powered down."]
    #[inline(always)]
    pub fn pden_vrefp(&mut self) -> PdenVrefpW<'_, Pdruncfg0Spec> {
        PdenVrefpW::new(self, 23)
    }
}
#[doc = "Power configuration register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`pdruncfg0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdruncfg0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pdruncfg0Spec;
impl crate::RegisterSpec for Pdruncfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pdruncfg0::R`](R) reader structure"]
impl crate::Readable for Pdruncfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`pdruncfg0::W`](W) writer structure"]
impl crate::Writable for Pdruncfg0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PDRUNCFG0 to value 0x00f8_0540"]
impl crate::Resettable for Pdruncfg0Spec {
    const RESET_VALUE: u32 = 0x00f8_0540;
}
