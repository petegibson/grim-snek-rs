#[doc = "Register `PRESETCTRLCLR[%s]` writer"]
pub type W = crate::W<PresetctrlclrSpec>;
#[doc = "Field `RST_CLR` writer - Writing ones to this register clears the corresponding bit or bits in the PRESETCTRLn register, if they are implemented. Bits that do not correspond to defined bits in PRESETCTRLn are reserved and only zeroes should be written to them."]
pub type RstClrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Writing ones to this register clears the corresponding bit or bits in the PRESETCTRLn register, if they are implemented. Bits that do not correspond to defined bits in PRESETCTRLn are reserved and only zeroes should be written to them."]
    #[inline(always)]
    pub fn rst_clr(&mut self) -> RstClrW<'_, PresetctrlclrSpec> {
        RstClrW::new(self, 0)
    }
}
#[doc = "Clear bits in PRESETCTRLn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`presetctrlclr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PresetctrlclrSpec;
impl crate::RegisterSpec for PresetctrlclrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`presetctrlclr::W`](W) writer structure"]
impl crate::Writable for PresetctrlclrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PRESETCTRLCLR[%s] to value 0"]
impl crate::Resettable for PresetctrlclrSpec {}
