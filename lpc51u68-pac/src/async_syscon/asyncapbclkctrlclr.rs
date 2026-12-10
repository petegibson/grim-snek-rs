#[doc = "Register `ASYNCAPBCLKCTRLCLR` writer"]
pub type W = crate::W<AsyncapbclkctrlclrSpec>;
#[doc = "Field `ACLK_CLR` writer - Writing ones to this register clears the corresponding bit or bits in the ASYNCAPBCLKCTRL register, if they are implemented. Bits that do not correspond to defined bits in ASYNCAPBCLKCTRL are reserved and only zeroes should be written to them."]
pub type AclkClrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Writing ones to this register clears the corresponding bit or bits in the ASYNCAPBCLKCTRL register, if they are implemented. Bits that do not correspond to defined bits in ASYNCAPBCLKCTRL are reserved and only zeroes should be written to them."]
    #[inline(always)]
    pub fn aclk_clr(&mut self) -> AclkClrW<'_, AsyncapbclkctrlclrSpec> {
        AclkClrW::new(self, 0)
    }
}
#[doc = "Clear bits in ASYNCAPBCLKCTRL\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncapbclkctrlclr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AsyncapbclkctrlclrSpec;
impl crate::RegisterSpec for AsyncapbclkctrlclrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`asyncapbclkctrlclr::W`](W) writer structure"]
impl crate::Writable for AsyncapbclkctrlclrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ASYNCAPBCLKCTRLCLR to value 0"]
impl crate::Resettable for AsyncapbclkctrlclrSpec {}
