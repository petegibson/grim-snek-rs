#[doc = "Register `FBWST` reader"]
pub type R = crate::R<FbwstSpec>;
#[doc = "Register `FBWST` writer"]
pub type W = crate::W<FbwstSpec>;
#[doc = "Field `WAITSTATES` reader - Wait states for signature generation."]
pub type WaitstatesR = crate::FieldReader;
#[doc = "Field `WAITSTATES` writer - Wait states for signature generation."]
pub type WaitstatesW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - Wait states for signature generation."]
    #[inline(always)]
    pub fn waitstates(&self) -> WaitstatesR {
        WaitstatesR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Wait states for signature generation."]
    #[inline(always)]
    pub fn waitstates(&mut self) -> WaitstatesW<'_, FbwstSpec> {
        WaitstatesW::new(self, 0)
    }
}
#[doc = "Wait state register\n\nYou can [`read`](crate::Reg::read) this register and get [`fbwst::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fbwst::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FbwstSpec;
impl crate::RegisterSpec for FbwstSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fbwst::R`](R) reader structure"]
impl crate::Readable for FbwstSpec {}
#[doc = "`write(|w| ..)` method takes [`fbwst::W`](W) writer structure"]
impl crate::Writable for FbwstSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FBWST to value 0xc005"]
impl crate::Resettable for FbwstSpec {
    const RESET_VALUE: u32 = 0xc005;
}
