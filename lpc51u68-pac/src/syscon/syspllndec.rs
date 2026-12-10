#[doc = "Register `SYSPLLNDEC` reader"]
pub type R = crate::R<SyspllndecSpec>;
#[doc = "Register `SYSPLLNDEC` writer"]
pub type W = crate::W<SyspllndecSpec>;
#[doc = "Field `NDEC` reader - Decoded N-divider coefficient value."]
pub type NdecR = crate::FieldReader<u16>;
#[doc = "Field `NDEC` writer - Decoded N-divider coefficient value."]
pub type NdecW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `NREQ` reader - NDEC reload request. When a 1 is written to this bit, the NDEC value is loaded into the PLL. Must be cleared by software for any subsequent load, or the PLL can be powered down and back up via the PDEN_SYS_PLL bit in the PDRUNCFG register if the NDEC value is changed."]
pub type NreqR = crate::BitReader;
#[doc = "Field `NREQ` writer - NDEC reload request. When a 1 is written to this bit, the NDEC value is loaded into the PLL. Must be cleared by software for any subsequent load, or the PLL can be powered down and back up via the PDEN_SYS_PLL bit in the PDRUNCFG register if the NDEC value is changed."]
pub type NreqW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:9 - Decoded N-divider coefficient value."]
    #[inline(always)]
    pub fn ndec(&self) -> NdecR {
        NdecR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bit 10 - NDEC reload request. When a 1 is written to this bit, the NDEC value is loaded into the PLL. Must be cleared by software for any subsequent load, or the PLL can be powered down and back up via the PDEN_SYS_PLL bit in the PDRUNCFG register if the NDEC value is changed."]
    #[inline(always)]
    pub fn nreq(&self) -> NreqR {
        NreqR::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:9 - Decoded N-divider coefficient value."]
    #[inline(always)]
    pub fn ndec(&mut self) -> NdecW<'_, SyspllndecSpec> {
        NdecW::new(self, 0)
    }
    #[doc = "Bit 10 - NDEC reload request. When a 1 is written to this bit, the NDEC value is loaded into the PLL. Must be cleared by software for any subsequent load, or the PLL can be powered down and back up via the PDEN_SYS_PLL bit in the PDRUNCFG register if the NDEC value is changed."]
    #[inline(always)]
    pub fn nreq(&mut self) -> NreqW<'_, SyspllndecSpec> {
        NreqW::new(self, 10)
    }
}
#[doc = "PLL N decoder\n\nYou can [`read`](crate::Reg::read) this register and get [`syspllndec::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`syspllndec::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SyspllndecSpec;
impl crate::RegisterSpec for SyspllndecSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`syspllndec::R`](R) reader structure"]
impl crate::Readable for SyspllndecSpec {}
#[doc = "`write(|w| ..)` method takes [`syspllndec::W`](W) writer structure"]
impl crate::Writable for SyspllndecSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SYSPLLNDEC to value 0"]
impl crate::Resettable for SyspllndecSpec {}
