#[doc = "Register `PDRUNCFGSET0` writer"]
pub type W = crate::W<Pdruncfgset0Spec>;
#[doc = "Field `PD_SET` writer - Writing ones to this register sets the corresponding bit or bits in the PDRUNCFG register, if they are implemented. Bits that do not correspond to defined bits in PDRUNCFG are reserved and only zeroes should be written to them."]
pub type PdSetW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Writing ones to this register sets the corresponding bit or bits in the PDRUNCFG register, if they are implemented. Bits that do not correspond to defined bits in PDRUNCFG are reserved and only zeroes should be written to them."]
    #[inline(always)]
    pub fn pd_set(&mut self) -> PdSetW<'_, Pdruncfgset0Spec> {
        PdSetW::new(self, 0)
    }
}
#[doc = "Set bits in PDRUNCFGn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdruncfgset0::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pdruncfgset0Spec;
impl crate::RegisterSpec for Pdruncfgset0Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`pdruncfgset0::W`](W) writer structure"]
impl crate::Writable for Pdruncfgset0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PDRUNCFGSET0 to value 0"]
impl crate::Resettable for Pdruncfgset0Spec {}
