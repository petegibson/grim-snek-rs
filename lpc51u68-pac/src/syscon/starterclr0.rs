#[doc = "Register `STARTERCLR0` writer"]
pub type W = crate::W<Starterclr0Spec>;
#[doc = "Field `START_CLR` writer - Writing ones to this register clears the corresponding bit or bits in the STARTERn register, if they are implemented. Bits that do not correspond to defined bits in STARTERn are reserved and only zeroes should be written to them."]
pub type StartClrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Writing ones to this register clears the corresponding bit or bits in the STARTERn register, if they are implemented. Bits that do not correspond to defined bits in STARTERn are reserved and only zeroes should be written to them."]
    #[inline(always)]
    pub fn start_clr(&mut self) -> StartClrW<'_, Starterclr0Spec> {
        StartClrW::new(self, 0)
    }
}
#[doc = "Clear bits in STARTERn\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`starterclr0::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Starterclr0Spec;
impl crate::RegisterSpec for Starterclr0Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`starterclr0::W`](W) writer structure"]
impl crate::Writable for Starterclr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets STARTERCLR0 to value 0"]
impl crate::Resettable for Starterclr0Spec {}
