#[doc = "Register `AHBCLKCTRLSET[%s]` writer"]
pub type W = crate::W<AhbclkctrlsetSpec>;
#[doc = "Field `CLK_SET` writer - Writing ones to this register sets the corresponding bit or bits in the AHBCLKCTRLn register, if they are implemented. Bits that do not correspond to defined bits in AHBCLKCTRLn are reserved and only zeroes should be written to them."]
pub type ClkSetW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Writing ones to this register sets the corresponding bit or bits in the AHBCLKCTRLn register, if they are implemented. Bits that do not correspond to defined bits in AHBCLKCTRLn are reserved and only zeroes should be written to them."]
    #[inline(always)]
    pub fn clk_set(&mut self) -> ClkSetW<'_, AhbclkctrlsetSpec> {
        ClkSetW::new(self, 0)
    }
}
#[doc = "Set bits in AHBCLKCTRLn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahbclkctrlset::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AhbclkctrlsetSpec;
impl crate::RegisterSpec for AhbclkctrlsetSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`ahbclkctrlset::W`](W) writer structure"]
impl crate::Writable for AhbclkctrlsetSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AHBCLKCTRLSET[%s] to value 0"]
impl crate::Resettable for AhbclkctrlsetSpec {}
