#[doc = "Register `THR1_LOW` reader"]
pub type R = crate::R<Thr1LowSpec>;
#[doc = "Register `THR1_LOW` writer"]
pub type W = crate::W<Thr1LowSpec>;
#[doc = "Field `THRLOW` reader - Low threshold value against which ADC results will be compared"]
pub type ThrlowR = crate::FieldReader<u16>;
#[doc = "Field `THRLOW` writer - Low threshold value against which ADC results will be compared"]
pub type ThrlowW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 4:15 - Low threshold value against which ADC results will be compared"]
    #[inline(always)]
    pub fn thrlow(&self) -> ThrlowR {
        ThrlowR::new(((self.bits >> 4) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 4:15 - Low threshold value against which ADC results will be compared"]
    #[inline(always)]
    pub fn thrlow(&mut self) -> ThrlowW<'_, Thr1LowSpec> {
        ThrlowW::new(self, 4)
    }
}
#[doc = "ADC Low Compare Threshold register 1: Contains the lower threshold level for automatic threshold comparison for any channels linked to threshold pair 1.\n\nYou can [`read`](crate::Reg::read) this register and get [`thr1_low::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`thr1_low::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Thr1LowSpec;
impl crate::RegisterSpec for Thr1LowSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`thr1_low::R`](R) reader structure"]
impl crate::Readable for Thr1LowSpec {}
#[doc = "`write(|w| ..)` method takes [`thr1_low::W`](W) writer structure"]
impl crate::Writable for Thr1LowSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets THR1_LOW to value 0"]
impl crate::Resettable for Thr1LowSpec {}
