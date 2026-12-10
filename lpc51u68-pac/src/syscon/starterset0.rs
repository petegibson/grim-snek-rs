#[doc = "Register `STARTERSET0` writer"]
pub type W = crate::W<Starterset0Spec>;
#[doc = "Field `START_SET` writer - Writing ones to this register sets the corresponding bit or bits in the STARTERn register, if they are implemented. Bits that do not correspond to defined bits in STARTERn are reserved and only zeroes should be written to them."]
pub type StartSetW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Writing ones to this register sets the corresponding bit or bits in the STARTERn register, if they are implemented. Bits that do not correspond to defined bits in STARTERn are reserved and only zeroes should be written to them."]
    #[inline(always)]
    pub fn start_set(&mut self) -> StartSetW<'_, Starterset0Spec> {
        StartSetW::new(self, 0)
    }
}
#[doc = "Set bits in STARTERn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`starterset0::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Starterset0Spec;
impl crate::RegisterSpec for Starterset0Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`starterset0::W`](W) writer structure"]
impl crate::Writable for Starterset0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets STARTERSET0 to value 0"]
impl crate::Resettable for Starterset0Spec {}
