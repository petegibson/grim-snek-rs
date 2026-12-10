#[doc = "Register `ASYNCAPBCLKCTRLSET` writer"]
pub type W = crate::W<AsyncapbclkctrlsetSpec>;
#[doc = "Field `ACLK_SET` writer - Writing ones to this register sets the corresponding bit or bits in the ASYNCAPBCLKCTRL register, if they are implemented. Bits that do not correspond to defined bits in ASYNCPRESETCTRL are reserved and only zeroes should be written to them."]
pub type AclkSetW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Writing ones to this register sets the corresponding bit or bits in the ASYNCAPBCLKCTRL register, if they are implemented. Bits that do not correspond to defined bits in ASYNCPRESETCTRL are reserved and only zeroes should be written to them."]
    #[inline(always)]
    pub fn aclk_set(&mut self) -> AclkSetW<'_, AsyncapbclkctrlsetSpec> {
        AclkSetW::new(self, 0)
    }
}
#[doc = "Set bits in ASYNCAPBCLKCTRL\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncapbclkctrlset::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AsyncapbclkctrlsetSpec;
impl crate::RegisterSpec for AsyncapbclkctrlsetSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`asyncapbclkctrlset::W`](W) writer structure"]
impl crate::Writable for AsyncapbclkctrlsetSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ASYNCAPBCLKCTRLSET to value 0"]
impl crate::Resettable for AsyncapbclkctrlsetSpec {}
