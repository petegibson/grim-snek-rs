#[doc = "Register `SYSPLLPDEC` reader"]
pub type R = crate::R<SyspllpdecSpec>;
#[doc = "Register `SYSPLLPDEC` writer"]
pub type W = crate::W<SyspllpdecSpec>;
#[doc = "Field `PDEC` reader - Decoded P-divider coefficient value."]
pub type PdecR = crate::FieldReader;
#[doc = "Field `PDEC` writer - Decoded P-divider coefficient value."]
pub type PdecW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `PREQ` reader - PDEC reload request. When a 1 is written to this bit, the PDEC value is loaded into the PLL. Must be cleared by software for any subsequent load, or the PLL can be powered down and back up via the PDEN_SYS_PLL bit in the PDRUNCFG register if the PDEC value is changed."]
pub type PreqR = crate::BitReader;
#[doc = "Field `PREQ` writer - PDEC reload request. When a 1 is written to this bit, the PDEC value is loaded into the PLL. Must be cleared by software for any subsequent load, or the PLL can be powered down and back up via the PDEN_SYS_PLL bit in the PDRUNCFG register if the PDEC value is changed."]
pub type PreqW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:6 - Decoded P-divider coefficient value."]
    #[inline(always)]
    pub fn pdec(&self) -> PdecR {
        PdecR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bit 7 - PDEC reload request. When a 1 is written to this bit, the PDEC value is loaded into the PLL. Must be cleared by software for any subsequent load, or the PLL can be powered down and back up via the PDEN_SYS_PLL bit in the PDRUNCFG register if the PDEC value is changed."]
    #[inline(always)]
    pub fn preq(&self) -> PreqR {
        PreqR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:6 - Decoded P-divider coefficient value."]
    #[inline(always)]
    pub fn pdec(&mut self) -> PdecW<'_, SyspllpdecSpec> {
        PdecW::new(self, 0)
    }
    #[doc = "Bit 7 - PDEC reload request. When a 1 is written to this bit, the PDEC value is loaded into the PLL. Must be cleared by software for any subsequent load, or the PLL can be powered down and back up via the PDEN_SYS_PLL bit in the PDRUNCFG register if the PDEC value is changed."]
    #[inline(always)]
    pub fn preq(&mut self) -> PreqW<'_, SyspllpdecSpec> {
        PreqW::new(self, 7)
    }
}
#[doc = "PLL P decoder\n\nYou can [`read`](crate::Reg::read) this register and get [`syspllpdec::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`syspllpdec::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SyspllpdecSpec;
impl crate::RegisterSpec for SyspllpdecSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`syspllpdec::R`](R) reader structure"]
impl crate::Readable for SyspllpdecSpec {}
#[doc = "`write(|w| ..)` method takes [`syspllpdec::W`](W) writer structure"]
impl crate::Writable for SyspllpdecSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SYSPLLPDEC to value 0"]
impl crate::Resettable for SyspllpdecSpec {}
