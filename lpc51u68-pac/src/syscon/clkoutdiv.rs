#[doc = "Register `CLKOUTDIV` reader"]
pub type R = crate::R<ClkoutdivSpec>;
#[doc = "Register `CLKOUTDIV` writer"]
pub type W = crate::W<ClkoutdivSpec>;
#[doc = "Field `DIV` reader - Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
pub type DivR = crate::FieldReader;
#[doc = "Field `DIV` writer - Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
pub type DivW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
    #[inline(always)]
    pub fn div(&self) -> DivR {
        DivR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
    #[inline(always)]
    pub fn div(&mut self) -> DivW<'_, ClkoutdivSpec> {
        DivW::new(self, 0)
    }
}
#[doc = "CLKOUT clock divider\n\nYou can [`read`](crate::Reg::read) this register and get [`clkoutdiv::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clkoutdiv::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ClkoutdivSpec;
impl crate::RegisterSpec for ClkoutdivSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`clkoutdiv::R`](R) reader structure"]
impl crate::Readable for ClkoutdivSpec {}
#[doc = "`write(|w| ..)` method takes [`clkoutdiv::W`](W) writer structure"]
impl crate::Writable for ClkoutdivSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CLKOUTDIV to value 0"]
impl crate::Resettable for ClkoutdivSpec {}
