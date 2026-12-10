#[doc = "Register `ASYNCPRESETCTRLSET` writer"]
pub type W = crate::W<AsyncpresetctrlsetSpec>;
#[doc = "Field `ARST_SET` writer - Writing ones to this register sets the corresponding bit or bits in the ASYNCPRESETCTRL register, if they are implemented. Bits that do not correspond to defined bits in ASYNCPRESETCTRL are reserved and only zeroes should be written to them."]
pub type ArstSetW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Writing ones to this register sets the corresponding bit or bits in the ASYNCPRESETCTRL register, if they are implemented. Bits that do not correspond to defined bits in ASYNCPRESETCTRL are reserved and only zeroes should be written to them."]
    #[inline(always)]
    pub fn arst_set(&mut self) -> ArstSetW<'_, AsyncpresetctrlsetSpec> {
        ArstSetW::new(self, 0)
    }
}
#[doc = "Set bits in ASYNCPRESETCTRL\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`asyncpresetctrlset::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AsyncpresetctrlsetSpec;
impl crate::RegisterSpec for AsyncpresetctrlsetSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`asyncpresetctrlset::W`](W) writer structure"]
impl crate::Writable for AsyncpresetctrlsetSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ASYNCPRESETCTRLSET to value 0"]
impl crate::Resettable for AsyncpresetctrlsetSpec {}
