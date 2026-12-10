#[doc = "Register `AHBCLKCTRLCLR[%s]` writer"]
pub type W = crate::W<AhbclkctrlclrSpec>;
#[doc = "Field `CLK_CLR` writer - Writing ones to this register clears the corresponding bit or bits in the AHBCLKCTRLn register, if they are implemented. Bits that do not correspond to defined bits in AHBCLKCTRLn are reserved and only zeroes should be written to them."]
pub type ClkClrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Writing ones to this register clears the corresponding bit or bits in the AHBCLKCTRLn register, if they are implemented. Bits that do not correspond to defined bits in AHBCLKCTRLn are reserved and only zeroes should be written to them."]
    #[inline(always)]
    pub fn clk_clr(&mut self) -> ClkClrW<'_, AhbclkctrlclrSpec> {
        ClkClrW::new(self, 0)
    }
}
#[doc = "Clear bits in AHBCLKCTRLn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahbclkctrlclr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AhbclkctrlclrSpec;
impl crate::RegisterSpec for AhbclkctrlclrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`ahbclkctrlclr::W`](W) writer structure"]
impl crate::Writable for AhbclkctrlclrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AHBCLKCTRLCLR[%s] to value 0"]
impl crate::Resettable for AhbclkctrlclrSpec {}
