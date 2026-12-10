#[doc = "Register `HWWAKE` reader"]
pub type R = crate::R<HwwakeSpec>;
#[doc = "Register `HWWAKE` writer"]
pub type W = crate::W<HwwakeSpec>;
#[doc = "Field `FORCEWAKE` reader - Force peripheral clocking to stay on during Deep Sleep and Power-down modes. When 1, clocking to peripherals is prevented from being shut down when the CPU enters Deep Sleep and Power-down modes. This is intended to allow a coprocessor to continue operating while the main CPU(s) are shut down."]
pub type ForcewakeR = crate::BitReader;
#[doc = "Field `FORCEWAKE` writer - Force peripheral clocking to stay on during Deep Sleep and Power-down modes. When 1, clocking to peripherals is prevented from being shut down when the CPU enters Deep Sleep and Power-down modes. This is intended to allow a coprocessor to continue operating while the main CPU(s) are shut down."]
pub type ForcewakeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FCWAKE` reader - Wake for Flexcomms. When 1, any Flexcomm FIFO reaching the level specified by its own TXLVL will cause peripheral clocking to wake up temporarily while the related status is asserted."]
pub type FcwakeR = crate::BitReader;
#[doc = "Field `FCWAKE` writer - Wake for Flexcomms. When 1, any Flexcomm FIFO reaching the level specified by its own TXLVL will cause peripheral clocking to wake up temporarily while the related status is asserted."]
pub type FcwakeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WAKEDMA` reader - Wake for DMA. When 1, DMA being busy will cause peripheral clocking to remain running until DMA completes. This is generally used in conjunction with bit 1 and/or 2 in order to prevent peripheral clocking from being shut down as soon as the cause of wake-up is cleared, but before DMA has completed its related activity."]
pub type WakedmaR = crate::BitReader;
#[doc = "Field `WAKEDMA` writer - Wake for DMA. When 1, DMA being busy will cause peripheral clocking to remain running until DMA completes. This is generally used in conjunction with bit 1 and/or 2 in order to prevent peripheral clocking from being shut down as soon as the cause of wake-up is cleared, but before DMA has completed its related activity."]
pub type WakedmaW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Force peripheral clocking to stay on during Deep Sleep and Power-down modes. When 1, clocking to peripherals is prevented from being shut down when the CPU enters Deep Sleep and Power-down modes. This is intended to allow a coprocessor to continue operating while the main CPU(s) are shut down."]
    #[inline(always)]
    pub fn forcewake(&self) -> ForcewakeR {
        ForcewakeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Wake for Flexcomms. When 1, any Flexcomm FIFO reaching the level specified by its own TXLVL will cause peripheral clocking to wake up temporarily while the related status is asserted."]
    #[inline(always)]
    pub fn fcwake(&self) -> FcwakeR {
        FcwakeR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - Wake for DMA. When 1, DMA being busy will cause peripheral clocking to remain running until DMA completes. This is generally used in conjunction with bit 1 and/or 2 in order to prevent peripheral clocking from being shut down as soon as the cause of wake-up is cleared, but before DMA has completed its related activity."]
    #[inline(always)]
    pub fn wakedma(&self) -> WakedmaR {
        WakedmaR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Force peripheral clocking to stay on during Deep Sleep and Power-down modes. When 1, clocking to peripherals is prevented from being shut down when the CPU enters Deep Sleep and Power-down modes. This is intended to allow a coprocessor to continue operating while the main CPU(s) are shut down."]
    #[inline(always)]
    pub fn forcewake(&mut self) -> ForcewakeW<'_, HwwakeSpec> {
        ForcewakeW::new(self, 0)
    }
    #[doc = "Bit 1 - Wake for Flexcomms. When 1, any Flexcomm FIFO reaching the level specified by its own TXLVL will cause peripheral clocking to wake up temporarily while the related status is asserted."]
    #[inline(always)]
    pub fn fcwake(&mut self) -> FcwakeW<'_, HwwakeSpec> {
        FcwakeW::new(self, 1)
    }
    #[doc = "Bit 3 - Wake for DMA. When 1, DMA being busy will cause peripheral clocking to remain running until DMA completes. This is generally used in conjunction with bit 1 and/or 2 in order to prevent peripheral clocking from being shut down as soon as the cause of wake-up is cleared, but before DMA has completed its related activity."]
    #[inline(always)]
    pub fn wakedma(&mut self) -> WakedmaW<'_, HwwakeSpec> {
        WakedmaW::new(self, 3)
    }
}
#[doc = "Configures special cases of hardware wake-up\n\nYou can [`read`](crate::Reg::read) this register and get [`hwwake::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hwwake::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HwwakeSpec;
impl crate::RegisterSpec for HwwakeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`hwwake::R`](R) reader structure"]
impl crate::Readable for HwwakeSpec {}
#[doc = "`write(|w| ..)` method takes [`hwwake::W`](W) writer structure"]
impl crate::Writable for HwwakeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets HWWAKE to value 0"]
impl crate::Resettable for HwwakeSpec {}
