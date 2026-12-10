#[doc = "Register `PRESETCTRLSET[%s]` writer"]
pub type W = crate::W<PresetctrlsetSpec>;
#[doc = "Field `RST_SET` writer - Writing ones to this register sets the corresponding bit or bits in the PRESETCTRLn register, if they are implemented. Bits that do not correspond to defined bits in PRESETCTRLn are reserved and only zeroes should be written to them."]
pub type RstSetW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Writing ones to this register sets the corresponding bit or bits in the PRESETCTRLn register, if they are implemented. Bits that do not correspond to defined bits in PRESETCTRLn are reserved and only zeroes should be written to them."]
    #[inline(always)]
    pub fn rst_set(&mut self) -> RstSetW<'_, PresetctrlsetSpec> {
        RstSetW::new(self, 0)
    }
}
#[doc = "Set bits in PRESETCTRLn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`presetctrlset::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PresetctrlsetSpec;
impl crate::RegisterSpec for PresetctrlsetSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`presetctrlset::W`](W) writer structure"]
impl crate::Writable for PresetctrlsetSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PRESETCTRLSET[%s] to value 0"]
impl crate::Resettable for PresetctrlsetSpec {}
