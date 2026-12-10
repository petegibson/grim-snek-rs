#[doc = "Register `THR0_HIGH` reader"]
pub type R = crate::R<Thr0HighSpec>;
#[doc = "Register `THR0_HIGH` writer"]
pub type W = crate::W<Thr0HighSpec>;
#[doc = "Field `THRHIGH` reader - High threshold value against which ADC results will be compared"]
pub type ThrhighR = crate::FieldReader<u16>;
#[doc = "Field `THRHIGH` writer - High threshold value against which ADC results will be compared"]
pub type ThrhighW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 4:15 - High threshold value against which ADC results will be compared"]
    #[inline(always)]
    pub fn thrhigh(&self) -> ThrhighR {
        ThrhighR::new(((self.bits >> 4) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 4:15 - High threshold value against which ADC results will be compared"]
    #[inline(always)]
    pub fn thrhigh(&mut self) -> ThrhighW<'_, Thr0HighSpec> {
        ThrhighW::new(self, 4)
    }
}
#[doc = "ADC High Compare Threshold register 0: Contains the upper threshold level for automatic threshold comparison for any channels linked to threshold pair 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`thr0_high::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`thr0_high::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Thr0HighSpec;
impl crate::RegisterSpec for Thr0HighSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`thr0_high::R`](R) reader structure"]
impl crate::Readable for Thr0HighSpec {}
#[doc = "`write(|w| ..)` method takes [`thr0_high::W`](W) writer structure"]
impl crate::Writable for Thr0HighSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets THR0_HIGH to value 0"]
impl crate::Resettable for Thr0HighSpec {}
