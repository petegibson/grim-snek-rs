#[doc = "Register `MCLKDIV` reader"]
pub type R = crate::R<MclkdivSpec>;
#[doc = "Register `MCLKDIV` writer"]
pub type W = crate::W<MclkdivSpec>;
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
    pub fn div(&mut self) -> DivW<'_, MclkdivSpec> {
        DivW::new(self, 0)
    }
}
#[doc = "I2S MCLK clock divider\n\nYou can [`read`](crate::Reg::read) this register and get [`mclkdiv::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mclkdiv::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MclkdivSpec;
impl crate::RegisterSpec for MclkdivSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mclkdiv::R`](R) reader structure"]
impl crate::Readable for MclkdivSpec {}
#[doc = "`write(|w| ..)` method takes [`mclkdiv::W`](W) writer structure"]
impl crate::Writable for MclkdivSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MCLKDIV to value 0"]
impl crate::Resettable for MclkdivSpec {}
