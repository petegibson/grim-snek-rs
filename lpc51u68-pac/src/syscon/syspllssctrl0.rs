#[doc = "Register `SYSPLLSSCTRL0` reader"]
pub type R = crate::R<Syspllssctrl0Spec>;
#[doc = "Register `SYSPLLSSCTRL0` writer"]
pub type W = crate::W<Syspllssctrl0Spec>;
#[doc = "Field `MDEC` reader - Decoded M-divider coefficient value."]
pub type MdecR = crate::FieldReader<u32>;
#[doc = "Field `MDEC` writer - Decoded M-divider coefficient value."]
pub type MdecW<'a, REG> = crate::FieldWriter<'a, REG, 17, u32>;
#[doc = "Field `MREQ` reader - MDEC reload request. When a 1 is written to this bit, the MDEC value is loaded into the PLL. Must be cleared by software for any subsequent load, or the PLL can be powered down and back up via the PDEN_SYS_PLL bit in the PDRUNCFG register if the MDEC value is changed."]
pub type MreqR = crate::BitReader;
#[doc = "Field `MREQ` writer - MDEC reload request. When a 1 is written to this bit, the MDEC value is loaded into the PLL. Must be cleared by software for any subsequent load, or the PLL can be powered down and back up via the PDEN_SYS_PLL bit in the PDRUNCFG register if the MDEC value is changed."]
pub type MreqW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SEL_EXT` reader - Select spread spectrum mode. Selects the source of the feedback divider value. For normal mode, this must be the value from the MDEC field in this register. For spread spectrum mode: SEL_EXT = 0, BANDSEL = 0, and UPLIMOFF = 1."]
pub type SelExtR = crate::BitReader;
#[doc = "Field `SEL_EXT` writer - Select spread spectrum mode. Selects the source of the feedback divider value. For normal mode, this must be the value from the MDEC field in this register. For spread spectrum mode: SEL_EXT = 0, BANDSEL = 0, and UPLIMOFF = 1."]
pub type SelExtW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:16 - Decoded M-divider coefficient value."]
    #[inline(always)]
    pub fn mdec(&self) -> MdecR {
        MdecR::new(self.bits & 0x0001_ffff)
    }
    #[doc = "Bit 17 - MDEC reload request. When a 1 is written to this bit, the MDEC value is loaded into the PLL. Must be cleared by software for any subsequent load, or the PLL can be powered down and back up via the PDEN_SYS_PLL bit in the PDRUNCFG register if the MDEC value is changed."]
    #[inline(always)]
    pub fn mreq(&self) -> MreqR {
        MreqR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Select spread spectrum mode. Selects the source of the feedback divider value. For normal mode, this must be the value from the MDEC field in this register. For spread spectrum mode: SEL_EXT = 0, BANDSEL = 0, and UPLIMOFF = 1."]
    #[inline(always)]
    pub fn sel_ext(&self) -> SelExtR {
        SelExtR::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:16 - Decoded M-divider coefficient value."]
    #[inline(always)]
    pub fn mdec(&mut self) -> MdecW<'_, Syspllssctrl0Spec> {
        MdecW::new(self, 0)
    }
    #[doc = "Bit 17 - MDEC reload request. When a 1 is written to this bit, the MDEC value is loaded into the PLL. Must be cleared by software for any subsequent load, or the PLL can be powered down and back up via the PDEN_SYS_PLL bit in the PDRUNCFG register if the MDEC value is changed."]
    #[inline(always)]
    pub fn mreq(&mut self) -> MreqW<'_, Syspllssctrl0Spec> {
        MreqW::new(self, 17)
    }
    #[doc = "Bit 18 - Select spread spectrum mode. Selects the source of the feedback divider value. For normal mode, this must be the value from the MDEC field in this register. For spread spectrum mode: SEL_EXT = 0, BANDSEL = 0, and UPLIMOFF = 1."]
    #[inline(always)]
    pub fn sel_ext(&mut self) -> SelExtW<'_, Syspllssctrl0Spec> {
        SelExtW::new(self, 18)
    }
}
#[doc = "PLL spread spectrum control 0\n\nYou can [`read`](crate::Reg::read) this register and get [`syspllssctrl0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`syspllssctrl0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Syspllssctrl0Spec;
impl crate::RegisterSpec for Syspllssctrl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`syspllssctrl0::R`](R) reader structure"]
impl crate::Readable for Syspllssctrl0Spec {}
#[doc = "`write(|w| ..)` method takes [`syspllssctrl0::W`](W) writer structure"]
impl crate::Writable for Syspllssctrl0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SYSPLLSSCTRL0 to value 0x0004_0000"]
impl crate::Resettable for Syspllssctrl0Spec {
    const RESET_VALUE: u32 = 0x0004_0000;
}
